use std::fs;
use anyhow::Result;
use clap::{Parser, Subcommand};
use glob::glob;
use move_binary_format::CompiledModule;
use move_binary_format::file_format::CompiledScript;

use move_parallel_sim::xray::{ModuleXRayEngine, ScriptXRayEngine};
use move_parallel_sim::conflict_engine::ConflictEngine;
use move_parallel_sim::reporter::print_human_report;

/// CLI Definition using Clap
#[derive(Parser)]
#[command(name = "move-sim")]
#[command(about = "Aptos Block-STM Parallel Test Simulator | ILE Labs", long_about = None)]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run parallel conflict simulation on Move bytecode
    Run {
        /// Paths to compiled Move transaction scripts to analyze (.mv files)
        #[arg(long, required = true, num_args = 1..)]
        txs: Vec<String>,

        /// Paths to Move modules defining shared resources (context for the engine)
        #[arg(long, num_args = 0..)]
        module: Vec<String>,

        /// Print plain-English fix suggestions for detected conflicts
        #[arg(long)]
        explain: bool,

        /// Output results in JSON format for CI/CD
        #[arg(long)]
        json: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Run { txs, module, explain, json } => {
          
            let report = move_parallel_sim::run_simulation(txs.clone(), module.clone())?;

            if *json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print_human_report(&report, txs.len(), *explain);
            }

            if report.total_conflicts > 0 {
                std::process::exit(1);
            }
        }
    }

    Ok(())
}
