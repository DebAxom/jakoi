mod activate;
mod add;
mod package;
mod remove;

#[tokio::main]
async fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() {
        println!("Jakoi v0");
        return;
    }

    let cmd = args.remove(0);

    match cmd.as_str() {
        "add" => add::invoke(&mut args).await,
        "rm" => remove::invoke(args[0].clone()),
        "use" => activate::invoke(args[0].clone()),
        _ => println!("Jakoi v0"),
    }
}
