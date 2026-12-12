use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

#[derive(Debug, PartialEq, Clone)]
pub struct Package {
    pub publisher: String,
    pub name: String,
    pub version: String,
}

impl FromStr for Package {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.strip_prefix('@').ok_or("Missing '@' prefix")?;

        let (package, version) = match input.split_once('#') {
            Some((package, version)) if !version.is_empty() => (package, version),
            Some(_) => return Err("Version cannot be empty".to_string()),
            None => (input, "latest"),
        };

        let (publisher, name) = package.split_once('/').ok_or("Expected format @publisher/name[#version]")?;

        if publisher.is_empty() || name.is_empty() || name.contains('/') || version.contains('#') {
            return Err("Invalid package format".to_string());
        }

        Ok(Package { publisher: publisher.to_string(), name: name.to_string(), version: version.to_string() })
    }
}

impl Package {
    pub fn is_installed(&self) -> bool {
        if self.version == "latest" {
            return false;
        }
        let pkg_path = Path::new("/opt/jakoi/store").join(format!("@{}/{}/{}", self.publisher, self.name, self.version));
        pkg_path.exists() && pkg_path.is_dir()
    }

    pub fn get_store_path(&self) -> Option<PathBuf> {
        if self.version == "latest" {
            return None;
        } else {
            return Some(PathBuf::from("/opt/jakoi/store").join(format!("@{}/{}/{}", self.publisher, self.name, self.version)));
        }
    }

    pub fn get_installed_versions(&self) -> Vec<String> {
        let package_path = PathBuf::from("/opt/jakoi/store").join(format!("@{}", self.publisher)).join(&self.name);
        let Ok(entries) = fs::read_dir(package_path) else {
            return Vec::new();
        };
        entries.filter_map(Result::ok).filter(|entry| entry.path().is_dir()).filter_map(|entry| entry.file_name().into_string().ok()).collect()
    }

    pub fn to_string(&self) -> String {
        format!("@{}/{}#{}", self.publisher, self.name, self.version)
    }
}
