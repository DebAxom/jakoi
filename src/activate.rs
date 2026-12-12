use crate::package::Package;
use std::fs;
use std::path::PathBuf;

pub fn invoke(arg: String) {
    let Ok(pkg) = arg.parse::<Package>() else {
        println!("{} is not a valid package !", arg);
        return;
    };

    if pkg.version == "latest" {
        println!("Kindly specify the version");
        return;
    }

    if !pkg.is_installed() {
        println!("Package {} is not installed !", pkg.to_string());
        return;
    }

    let metadata_file_path = PathBuf::from("/opt/jakoi/store").join(format!("@{}", &pkg.publisher)).join(&pkg.name).join("metadata");

    let old_links: Vec<String> = fs::read_to_string(&metadata_file_path).unwrap().lines().skip(1).map(String::from).collect();
    for link in old_links {
        fs::remove_file(link).unwrap();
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

    let mut symlinks = Vec::new();

    for executable_file in bins {
        let Some(bin_name) = executable_file.file_name() else {
            continue;
        };

        let symlink = PathBuf::from("/opt/jakoi/bin").join(bin_name);

        symlinks.push(symlink.to_string_lossy().to_string());

        std::os::unix::fs::symlink(&executable_file, &symlink).unwrap();
    }

    fs::write(&metadata_file_path, format!("{}\n{}", pkg.version, symlinks.join("\n"))).unwrap();
}
