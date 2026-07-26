use anyhow::Ok;
use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

use crate::{parser::parse_telegram, status::AppStatus};

mod model;
mod parser;
mod status;

#[derive(Parser)]
#[command(name = "P1 monitor")]
#[command(about = "P1 monitor written in Rust")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Args)]
struct RunArgs {
    #[arg(short, long)]
    file: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    #[command(arg_required_else_help = true)]
    #[command(about = "Parse a text file with a test telegram in it. Used for manual testing.")]
    ParseFile {
        /// The file to read
        file: PathBuf,
    },
    #[command(about = "Run the application")]
    Run(RunArgs),
    #[command(about = "Display status of the application")]
    Status {},
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::ParseFile { file } => {
            let raw = std::fs::read_to_string(file)?;
            let measurement = parser::parse_telegram(&raw)?;
            let json = serde_json::to_string_pretty(&measurement)?;
            println!("{json}");
            Ok(())
        }
        Commands::Run(args) => {
            match args.file {
                Some(file) => {
                    let mut status: AppStatus =
                        AppStatus::new(format!("file://{}", file).to_string());
                    let raw = std::fs::read_to_string(file)?;
                    let measurement = parse_telegram(&raw.to_string())?;
                    status.record_success(measurement.clone(), raw);
                    let json = serde_json::to_string_pretty(&status)?;
                    println!("{json}")
                }
                None => {
                    println!("Running without file")
                }
            }

            Ok(())
        }
        Commands::Status {} => Ok(()),
    }
}
