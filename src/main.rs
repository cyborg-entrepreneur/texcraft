//! texcraft - A CLI-first LaTeX editing tool with live browser preview

use clap::Parser;
use colored::Colorize;
use std::process::ExitCode;

mod cli;
mod compiler;
mod completion;
mod copilot;
mod journals;
mod parser;
mod server;
mod stats;
mod templates;
mod validator;

use cli::{Cli, Commands};

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Init { template, name } => cli::commands::init(template, name).await,
        Commands::Build {
            file,
            engine,
            output,
            no_cache,
        } => cli::commands::build(file, engine, output, no_cache).await,
        Commands::Watch { file, port } => cli::commands::watch(file, port).await,
        Commands::Check { file } => cli::commands::check(file).await,
        Commands::Templates { action } => cli::commands::templates(action).await,
        Commands::Complete { file, line, col } => cli::commands::complete(file, line, col).await,
        Commands::Export { file, format } => cli::commands::export(file, format).await,
        Commands::Journal { action } => cli::commands::journal(action).await,
        Commands::Copilot { action } => cli::commands::copilot(action).await,
        Commands::Stats { action } => cli::commands::stats(action).await,
    };

    match result {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{} {}", "error:".red().bold(), e);
            ExitCode::FAILURE
        }
    }
}
