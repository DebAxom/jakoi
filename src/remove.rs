use crate::package::Package;

pub fn invoke(arg: String){
    let Ok(mut pkg) = arg.parse::<Package>() else {
        println!("{} is not a valid package !", arg);
        return;
    };

    let all_versions = pkg.get_installed_versions();

    if all_versions.len() == 1 && pkg.version == "latest" { pkg.version = all_versions[0].clone(); }

    if !pkg.is_installed() {
        println!("Package {} is not installed !", pkg.to_string());
        return;
    }

    if !all_versions.is_empty() && pkg.version == "latest" {
        println!("Kindly specify the version to remove");
        println!("Versions Available :");
        for version in all_versions {
            println!("@{}/{}#{}",pkg.publisher,pkg.name,version);
        }
        return;
    }

}