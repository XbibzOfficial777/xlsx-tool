mod commands;
mod ui;
use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;
use xlsxrefine_core::error::Result;
#[derive(Parser)]
#[command(
    name = "xlsxrefine",
    version,
    about = "Inspect, clean and format workbooks with a reviewable transformation plan"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}
#[derive(Args)]
struct Model {
    #[arg(long)]
    provider: Option<String>,
    #[arg(long)]
    model: Option<String>,
}
#[derive(Subcommand)]
enum Command {
    /// Inspect workbook structure, semantic types and anomalies
    Inspect {
        file: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Preview and apply an AI-generated cleanup plan
    Clean {
        input: PathBuf,
        #[arg(short, long)]
        output: Option<PathBuf>,
        #[command(flatten)]
        model: Model,
        #[arg(
            long,
            default_value = "Inspect and clean this workbook. Protect formulas and identifiers."
        )]
        prompt: String,
        #[arg(long)]
        yes: bool,
        #[arg(long)]
        dry_run: bool,
    },
    /// Interactively inspect and edit a working copy
    Chat {
        file: PathBuf,
        #[command(flatten)]
        model: Model,
    },
    /// Show token usage, costs and request history
    Usage {
        #[arg(long, default_value = "all")]
        period: String,
        #[arg(long)]
        provider: Option<String>,
        #[arg(long)]
        export_csv: Option<PathBuf>,
        #[arg(long)]
        export_json: Option<PathBuf>,
    },
    /// Manage provider configuration
    Config {
        #[command(subcommand)]
        action: commands::config::Action,
    },
}
#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("xlsxrefine: {e}");
        std::process::exit(1)
    }
}
async fn run() -> Result<()> {
    use commands::*;
    match Cli::parse().command {
        Command::Inspect { file, json } => inspect::show(&file, json),
        Command::Config { action } => config::set(action),
        Command::Usage {
            period,
            provider,
            export_csv,
            export_json,
        } => usage::show(&period, provider, export_csv, export_json),
        Command::Clean {
            input,
            output,
            model,
            prompt,
            yes,
            dry_run,
        } => {
            let cfg = config::resolve(model)?;
            let output = output.unwrap_or_else(|| {
                input.with_file_name(format!(
                    "{}.cleaned.xlsx",
                    input.file_stem().unwrap_or_default().to_string_lossy()
                ))
            });
            clean::run(&cfg, &input, &output, &prompt, yes, dry_run, &mut vec![])
                .await
                .map(|_| ())
        }
        Command::Chat { file, model } => chat::run(&file, &config::resolve(model)?).await,
    }
}
