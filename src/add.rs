use crate::package::Package;
use reqwest;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::PathBuf;
use tokio::task::JoinSet;

#[derive(Debug, Deserialize)]
struct PackageResponse {
    pub publisher: String,
    pub name: String,
    pub version: String,
    #[serde(rename = "type")]
    pub package_type: String,
    pub artifacts: Vec<Artifact>,
    pub requirements: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Artifact {
    pub arch: String,
    pub link: String,
    pub hash256: String,
}

#[derive(Debug, Clone)]
struct ResolvedPackage {
    pub package: Package,
    pub package_type: String,
    pub url: String,
    pub hash256: String,
    pub requirements: Vec<String>,
}

impl std::ops::Deref for ResolvedPackage {
    type Target = Package;

    fn deref(&self) -> &Self::Target {
        &self.package
    }
}

#[derive(Debug, Clone)]
struct DownloadedPackage {
    pub package: Package,
    pub package_type: String,
    pub download_path: PathBuf,
    pub fresh_install: bool,
}

impl std::ops::Deref for DownloadedPackage {
    type Target = Package;
    fn deref(&self) -> &Self::Target {
        &self.package
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JakoiJSON {
    pub publisher: String,
    pub name: String,
    pub version: String,
    #[serde(rename = "type")]
    pub package_type: String,
    pub requirements: Option<Vec<String>>,
}

async fn fetch_package(client: &reqwest::Client, package: &Package, arch: &str) -> Result<ResolvedPackage, Box<dyn std::error::Error + Send + Sync>> {
    let url = format!("http://localhost:3000/pkg/@{}/{}/{}", package.publisher, package.name, package.version);
    let response = client.get(&url).send().await?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Err(format!("Package @{}/{}#{} not found", package.publisher, package.name, package.version).into());
    }
    let response: PackageResponse = response.error_for_status()?.json().await?;
    let artifact = response.artifacts.iter().find(|a| a.arch == arch).ok_or("No matching artifact found")?;
    Ok(ResolvedPackage {
        package: Package { publisher: response.publisher, name: response.name, version: response.version },
        package_type: response.package_type,
        url: artifact.link.clone(),
        hash256: artifact.hash256.clone(),
        requirements: response.requirements.clone(),
    })
}

async fn resolve_dependencies(client: &reqwest::Client, initial: Vec<Package>, arch: &'static str) -> Result<Vec<ResolvedPackage>, Box<dyn std::error::Error + Send + Sync>> {
    let mut pending: VecDeque<Package> = initial.into();
    let mut visited: HashSet<String> = HashSet::new();
    let mut resolved: Vec<ResolvedPackage> = Vec::new();

    while !pending.is_empty() {
        let mut set = JoinSet::new();

        // Fetch all currently pending packages concurrently.
        while let Some(pkg) = pending.pop_front() {
            let id = format!("@{}/{}#{}", pkg.publisher, pkg.name, pkg.version);

            if !visited.insert(id) {
                continue;
            }

            let client = client.clone();
            set.spawn(async move { fetch_package(&client, &pkg, arch).await });
        }

        // Collect results and discover the next dependencies.
        while let Some(result) = set.join_next().await {
            let pkg = result??;

            if pkg.package_type != "lib" {
                for dep in &pkg.requirements {
                    let dependency: Package = dep.parse().map_err(|e: String| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
                    pending.push_back(dependency);
                }
            }

            resolved.push(pkg);
        }
    }

    Ok(resolved)
}

async fn download_packages(packages: &[ResolvedPackage]) -> Result<Vec<DownloadedPackage>, Box<dyn std::error::Error + Send + Sync>> {
    let client = reqwest::Client::new();
    let mut set: JoinSet<Result<DownloadedPackage, Box<dyn std::error::Error + Send + Sync>>> = JoinSet::new();

    for pkg in packages {
        let client = client.clone();
        let pkg = pkg.clone();

        set.spawn(async move {
            let destination = PathBuf::from("/opt/jakoi/tmp");

            tokio::fs::create_dir_all(&destination).await?;

            let response = client.get(&pkg.url).send().await?.error_for_status()?;
            let bytes = response.bytes().await?;

            // Verify SHA-256.
            let mut hasher = Sha256::new();
            hasher.update(&bytes);

            let hash_hex = format!("{:x}", hasher.finalize());
            if hash_hex != pkg.hash256 {
                return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Hash mismatch for @{}/{}#{}", pkg.publisher, pkg.name, pkg.version)).into());
            }

            // Save the artifact.
            let artifact_path = destination.join(format!("@{}.{}#{}", pkg.publisher, pkg.name, pkg.version));
            tokio::fs::write(&artifact_path, &bytes).await?;

            println!("Downloaded and verified @{}/{}#{}", pkg.publisher, pkg.name, pkg.version);

            let fresh_install = pkg.get_installed_versions().is_empty();
            Ok(DownloadedPackage { package: pkg.package, package_type: pkg.package_type, download_path: artifact_path, fresh_install: fresh_install })
        });
    }

    let mut artifact_paths = Vec::new();

    while let Some(result) = set.join_next().await {
        let downloaded_pkg = result??;
        artifact_paths.push(downloaded_pkg);
    }

    Ok(artifact_paths)
}

pub async fn invoke(args: &mut Vec<String>) {
    if args.is_empty() {
        eprintln!("No package specified for installation !");
        return;
    }

    let mut pkgs: Vec<Package> = Vec::new();

    for arg in args {
        let Ok(pkg): Result<Package, String> = arg.parse() else {
            println!("Invalid package format : {}", arg);
            continue;
        };
        if pkg.is_installed() {
            println!("Package @{}/{}#{} is already installed !", pkg.publisher, pkg.name, pkg.version);
        } else {
            pkgs.push(pkg);
        }
    }

    if pkgs.is_empty() {
        eprintln!("No valid packages to install !");
        return;
    }

    let arch = std::env::consts::ARCH;
    let client = reqwest::Client::new();

    let mut pkgs = match resolve_dependencies(&client, pkgs, arch).await {
        Ok(pkgs) => pkgs,
        Err(err) => {
            eprintln!("Dependency resolution failed : {:?}", err);
            return;
        }
    };

    // Retain only those packages which aren't installed
    pkgs.retain(|x| !x.is_installed());
    if pkgs.is_empty() {
        println!("No packages to install !");
        return;
    }

    // Get downloaded packages
    let pkgs = match download_packages(&pkgs).await {
        Ok(pkgs) => pkgs,
        Err(err) => {
            eprintln!("Package download failed : {err:?}");
            return;
        }
    };

    // Unpack artifacts and move to store
    for pkg in &pkgs {
        let destination = pkg.get_store_path().unwrap();

        // Create the destination directory.
        tokio::fs::create_dir_all(&destination).await.unwrap();

        // Open the downloaded archive.
        let archive = fs::File::open(&pkg.download_path).unwrap();

        // Decompress Zstandard and extract the tar archive.
        let decoder = zstd::Decoder::new(archive).unwrap();
        let mut tar = tar::Archive::new(decoder);

        tar.unpack(&destination).unwrap();

        println!("Extracted package @{}/{}#{}", pkg.publisher, pkg.name, pkg.version);

        // Remove the downloaded archive after successful extraction.
        tokio::fs::remove_file(&pkg.download_path).await.unwrap();
    }

    // Linking libraries with binaries
    for pkg in pkgs {
        if pkg.package_type == "lib" {
            continue;
        }

        let Ok(content) = fs::read_to_string(pkg.get_store_path().unwrap().join("jakoi.json")) else {
            return;
        };

        let Ok(data) = serde_json::from_str::<JakoiJSON>(&content) else {
            eprintln!("Failed to parse jakoi.json of package at {:?}", pkg.get_store_path().unwrap());
            return;
        };

        let mut lib_origins = vec!["$ORIGIN/../libs".to_string()];
        if let Some(ref external_libs) = data.requirements {
            let conn = Connection::open("/opt/jakoi/database.db").unwrap();
            for x in external_libs {
                let Ok(external_lib) = x.to_string().parse::<Package>() else {
                    println!("Failed to parse external library path: {}", x);
                    continue;
                };
                lib_origins.push(external_lib.get_store_path().unwrap().to_string_lossy().to_string());
                conn.execute("INSERT INTO dependencies (pkg, dependency) VALUES (?, ?)", [pkg.to_string(), external_lib.to_string()]).unwrap();
            }
            conn.close().unwrap();
        }

        // Metadata /opt/jakoi/store/@publisher/name/metadata file contains the version in the first line and the symlinks to binaries in the subsequent lines
        let metadata_file_path = PathBuf::from("/opt/jakoi/store").join(format!("@{}", &pkg.publisher)).join(&pkg.name).join("metadata");

        let mut symlinks: Vec<String> = Vec::new();

        if !pkg.fresh_install {
            // If it is not a fresh install unlink the existing binaries
            let old_links: Vec<String> = fs::read_to_string(&metadata_file_path).unwrap().lines().skip(1).map(String::from).collect();
            for link in old_links {
                fs::remove_file(link).unwrap();
            }
        }

        let bin_dir = pkg.get_store_path().unwrap().join("bin");

        let mut bins: Vec<PathBuf> = Vec::new();

        let Ok(entries) = fs::read_dir(&bin_dir) else {
            println!("Failed to read package bin directory");
            return;
        };

        for entry in entries {
            let Ok(entry) = entry else {
                continue;
            };

            let path = entry.path();

            if path.is_file() {
                bins.push(path);
            }
        }

        for bin in bins {
            let lib_path = lib_origins.join(":");

            let Ok(status) = std::process::Command::new("/opt/jakoi/patchelf").arg("--set-rpath").arg(&lib_path).arg(&bin).status() else {
                println!("Couldn't link the libraries");
                return;
            };

            if !status.success() {
                println!("Failed to configure RUNPATH");
                return;
            }

            let Some(bin_name) = bin.file_name() else {
                continue;
            };

            let symlink = PathBuf::from("/opt/jakoi/bin").join(bin_name);

            symlinks.push(symlink.to_string_lossy().to_string());

            if let Err(err) = std::os::unix::fs::symlink(&bin, &symlink) {
                println!("Failed to create symlink: {}", err);
                return;
            }
        }

        fs::write(&metadata_file_path, format!("{}\n{}", pkg.version, symlinks.join("\n"))).unwrap();
    }
}
