pub mod models;
pub mod xray;
pub mod conflict_engine;
pub mod reporter;

use glob::glob;
use move_binary_format::CompiledModule;
use move_binary_format::file_format::CompiledScript;

use crate::xray::{ModuleXRayEngine, ScriptXRayEngine};
use crate::models::ConflictReport;

// ---  Architecture API ---

pub struct XRayEngine;
pub struct CollisionMatrix;

pub struct MoveBytecode {
    pub path: String,
    pub bytes: Vec<u8>,
}

pub type SimError = anyhow::Error;

/// The primary entry point for third-party tools.
/// Decouples the simulation logic from the CLI.
pub trait ParallelSimulator {
    /// Consumes a set of Move Bytecode artifacts and returns a conflict analysis.
    fn analyze_parallel_hazards(
        &self, 
        artifacts: Vec<MoveBytecode>
    ) -> Result<ConflictReport, SimError>;
}

// Implementation of the primary entry point
pub struct Simulator;

impl ParallelSimulator for Simulator {
    fn analyze_parallel_hazards(
        &self, 
        artifacts: Vec<MoveBytecode>
    ) -> Result<ConflictReport, SimError> {
        let mut access_sets = Vec::new();

        for artifact in artifacts {
            if let Ok(module) = CompiledModule::deserialize(&artifact.bytes) {
                let engine = ModuleXRayEngine::new(&module);
                access_sets.extend(engine.analyze_functions());
            } else if let Ok(script) = CompiledScript::deserialize(&artifact.bytes) {
                let engine = ScriptXRayEngine::new(&script);
                let mut set = engine.analyze();
                set.script_name = artifact.path;
                access_sets.push(set);
            }
        }

        if access_sets.is_empty() {
            anyhow::bail!("No compiled Move bytecode found to simulate.");
        }

        Ok(crate::conflict_engine::ConflictEngine::analyze(&access_sets))
    }
}

// --- Internal Helper for the CLI and movetest-toolkit ---

/// A convenience function for external tools (like movetest-toolkit) 
/// to run the simulation directly in-memory without calling the CLI.
pub fn run_simulation(tx_patterns: Vec<String>, _module_patterns: Vec<String>) -> anyhow::Result<ConflictReport> {
    let mut artifacts = Vec::new();

    for pattern in tx_patterns {
        for entry in glob(&pattern).expect("Failed to read glob pattern") {
            if let Ok(path) = entry {
                let bytes = std::fs::read(&path)?;
                let name = path.file_name().unwrap().to_string_lossy().to_string();
                artifacts.push(MoveBytecode { path: name, bytes });
            }
        }
    }

    let simulator = Simulator;
    simulator.analyze_parallel_hazards(artifacts)
}
