use colored::*;
use crate::models::ConflictReport;

pub fn print_human_report(report: &ConflictReport, tx_count: usize, explain: bool) {
    println!("\n{}", "Move Parallel Test Simulator v0.1.0 | ILE Labs".bold().cyan());
    println!("{}", "--------------------------------------------------".cyan());
    println!("Scanning {} transactions...", tx_count.to_string().yellow());

    if report.total_conflicts == 0 {
        println!("\n{}", "✅ NO CONFLICTS DETECTED".bold().green());
        println!("All transactions can execute in parallel via Block-STM.");
    } else {
        println!("\n{}", format!("⚠ FOUND {} CONFLICTS", report.total_conflicts).bold().red());
        
        for detail in &report.details {
            println!("\n{}", "---------------------------------------".bright_black());
            println!("{}: {}", "Conflict Type".bold(), detail.conflict_type.red());
            println!("{}: {}::{}::{}", 
                "Resource".bold(), 
                detail.colliding_resource.address, 
                detail.colliding_resource.module, 
                detail.colliding_resource.struct_name
            );
            println!("{} {} vs {}", "Participants".bold(), format!("TX {}", detail.tx_a_index).yellow(), format!("TX {}", detail.tx_b_index).yellow());
            println!("{}: {}", "Outcome".bold(), detail.predicted_outcome.bright_red());
            
            if explain {
                if let Some(fix) = &detail.fix_suggestion {
                    println!("\n💡 {}", fix.bold().green());
                }
            }
        }
    }

    println!("\n{}", "Summary:".bold());
    println!("  Safe:      {}", report.safe_indices.len().to_string().green());
    println!("  Aborted:   {}", (tx_count - report.safe_indices.len()).to_string().red());
    println!("{}\n", "--------------------------------------------------".cyan());
}
