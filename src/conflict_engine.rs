use crate::models::{ConflictPair, ConflictReport, ResourceKey, TransactionAccessSet};

pub struct ConflictEngine;

impl ConflictEngine {
    pub fn analyze(transactions: &[TransactionAccessSet]) -> ConflictReport {
        let mut details = Vec::new();
        let n = transactions.len();

        for i in 0..n {
            for j in (i + 1)..n {
                let tx_a = &transactions[i];
                let tx_b = &transactions[j];

                // Check W-W
                for write_a in &tx_a.writes {
                    if tx_b.writes.contains(write_a) {
                        details.push(Self::create_pair(i, j, write_a, "W-W"));
                    }
                }

                // Check W-R (A writes, B reads)
                for write_a in &tx_a.writes {
                    if tx_b.reads.contains(write_a) {
                        details.push(Self::create_pair(i, j, write_a, "W-R"));
                    }
                }

                // Block-STM MVCC handles Earlier Read / Later Write safely!
                // R-W conflicts do not cause an abort for the later transaction.
            }
        }

        let mut aborted = std::collections::HashSet::new();
        for detail in &details {
            aborted.insert(detail.tx_b_index);
        }
        let mut safe_indices = Vec::new();
        for i in 0..n {
            if !aborted.contains(&i) {
                safe_indices.push(i);
            }
        }

        ConflictReport {
            total_conflicts: details.len(),
            safe_indices,
            details,
        }
    }

    fn create_pair(i: usize, j: usize, resource: &ResourceKey, c_type: &str) -> ConflictPair {
        let fix = Self::generate_fix_suggestion(c_type, resource);
        ConflictPair {
            tx_a_index: i,
            tx_b_index: j,
            colliding_resource: resource.clone(),
            conflict_type: c_type.to_string(),
            predicted_outcome: format!("Transaction {} would be aborted and retried.", j),
            fix_suggestion: fix,
        }
    }

    /// The Heuristic Engine for the --explain flag
    fn generate_fix_suggestion(conflict_type: &str, resource: &ResourceKey) -> Option<String> {
        let name = resource.struct_name.to_lowercase();
        if conflict_type == "W-W" {
            if name.contains("counter") || name.contains("stats") || name.contains("config") {
                Some("Fix: Consider using `aptos_framework::aggregator_v2` for highly contended global counters to enable parallel additions without W-W aborts.".to_string())
            } else if name.contains("pool") || name.contains("amm") {
                Some("Fix: Liquidity pools naturally bottleneck on W-W operations. Consider sharding the pool or using deferral strategies if high throughput is required.".to_string())
            } else {
                Some("Fix: Multiple transactions are writing to the exact same resource. Try to separate shared state or use Aptos Objects to partition data per user.".to_string())
            }
        } else if conflict_type == "W-R" {
            Some("Fix: One transaction reads data while another modifies it. Ensure these do not need to execute in the same block, or separate the configuration state from the user state.".to_string())
        } else {
            None
        }
    }
}
