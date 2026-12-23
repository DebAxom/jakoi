mod activate;
mod add;
mod package;
mod remove;

use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() {
        println!("Jakoi v0");
        return ExitCode::SUCCESS;
    }

    let cmd = args.remove(0);

    match cmd.as_str() {
        "add" => {
            add::invoke(&mut args).await;
            ExitCode::SUCCESS
        }
        "rm" => match args.as_slice() {
            [pkg] => {
                remove::invoke(pkg.clone());
                ExitCode::SUCCESS
            }
            _ => {
                eprintln!("Usage: jakoi rm @publisher/package[#version]");
                ExitCode::FAILURE
            }
        },
        "use" => match args.as_slice() {
            [pkg] => {
                activate::invoke(pkg.clone());
                ExitCode::SUCCESS
            }
            _ => {
                eprintln!("Usage: jakoi use @publisher/package#version");
                ExitCode::FAILURE
            }
        },
        _ => {
            println!("Jakoi v0");
            ExitCode::FAILURE
        }
    }
}
