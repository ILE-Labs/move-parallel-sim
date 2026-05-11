use clap::Parser;
use colored::*;
use move_parallel_sim::run_simulation;

#[derive(Parser)]
#[command(name = "movetest")]
struct MovetestCli {
    #[arg(default_value = "..")]
    path: String,

    /// THE NEW FLAG: Run Block-STM parallel conflict simulation
    #[arg(long)]
    parallel_sim: bool,
}

fn main() -> anyhow::Result<()> {
    let cli = MovetestCli::parse();

    println!("\n{}", "[1/2] Running Functional Tests...".bold().cyan());
    let output = std::process::Command::new("aptos")
        .args(["move", "test", "--package-dir", &cli.path])
        .output()?;

    if output.status.success() {
        println!("{}", String::from_utf8_lossy(&output.stdout));
        println!("{} Functional Tests ....... {}", "✓".green(), "[PASS]".green());
    } else {
        println!("{}", String::from_utf8_lossy(&output.stderr));
        println!("{} Functional Tests ....... {}", "✘".red(), "[FAIL]".red());
        std::process::exit(1);
    }
    // If the user didn't ask for parallel simulation, exit normally.
    if !cli.parallel_sim {
        return Ok(());
    }

    // --- THE BRIDGE INITIATES ---
    println!("\n{}", "[2/2] Running Block-STM Parallel Simulation...".bold().cyan());

    // Point the simulator at the directory where movetest just compiled the test bytecode
    let artifact_paths = vec![format!("{}/build/*/bytecode_modules/*.mv", cli.path)];

    match run_simulation(artifact_paths, vec![]) {
        Ok(report) => {
            if report.total_conflicts == 0 {
                println!("{} All transactions are parallel-safe.", "✓ [PASS]".green());
            } else {
                println!("\n{}", "⚠ WARNING: Parallel Bottleneck Detected".bold().red());
                
                for detail in report.details {
                    println!("Resource: {}::{}::{}", 
                        detail.colliding_resource.address, 
                        detail.colliding_resource.module, 
                        detail.colliding_resource.struct_name
                    );
                    println!("Conflict: {} between [TX {}] and [TX {}]", 
                        detail.conflict_type.red(), 
                        detail.tx_a_index, 
                        detail.tx_b_index
                    );
                    println!("Effect: {}\n", detail.predicted_outcome);
                }
                
                println!("{}", "Final Result: FUNCTIONAL PASS | PARALLEL FAIL".bold().red());
                std::process::exit(1); // Fail the CI pipeline
            }
        }
        Err(e) => {
            println!("{} Simulation failed to run: {}", "ERROR:".red(), e);
        }
    }

    Ok(())
}
