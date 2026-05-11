use move_parallel_sim::models::{TransactionAccessSet, ResourceKey, AccessType};
use move_parallel_sim::conflict_engine::ConflictEngine;

fn mock_resource(name: &str) -> ResourceKey {
    ResourceKey {
        address: "0x42".to_string(),
        module: "ConflictLab".to_string(),
        struct_name: name.to_string(),
        access_type: AccessType::GlobalResource,
    }
}

#[test]
fn test_write_write_conflict() {
    let tx_a = TransactionAccessSet {
        script_name: "tx_a.mv".to_string(),
        reads: vec![],
        writes: vec![mock_resource("Counter")],
    };
    
    let tx_b = TransactionAccessSet {
        script_name: "tx_b.mv".to_string(),
        reads: vec![],
        writes: vec![mock_resource("Counter")],
    };

    let report = ConflictEngine::analyze(&[tx_a, tx_b]);
    
    assert_eq!(report.total_conflicts, 1);
    assert_eq!(report.details[0].conflict_type, "W-W");
    // Ensure the heuristic engine picked up the word "Counter"
    assert!(report.details[0].fix_suggestion.as_ref().unwrap().contains("aggregator_v2"));
}

#[test]
fn test_safe_parallel_execution() {
    let tx_a = TransactionAccessSet {
        script_name: "tx_a.mv".to_string(),
        reads: vec![],
        writes: vec![mock_resource("UserBalance")],
    };
    
    let tx_b = TransactionAccessSet {
        script_name: "tx_b.mv".to_string(),
        reads: vec![],
        writes: vec![mock_resource("ProtocolConfig")],
    };

    let report = ConflictEngine::analyze(&[tx_a, tx_b]);
    
    assert_eq!(report.total_conflicts, 0);
    assert_eq!(report.safe_indices.len(), 2);
}
