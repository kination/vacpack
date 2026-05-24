use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "vpack", about = "...TODO...", version = "0.0.1")]

struct Cli {
    #[command(subcommand)]
    cmd: Command,
}


#[derive(Subcommand)]
enum Command {
    Version,
}

fn main() {
    let cli = Cli::parse();

    match &cli.cmd {
        Command::Version => {
            println!("Version: {}", env!("CARGO_PKG_VERSION"))
        }
    }
}
