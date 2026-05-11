use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AccessType {
    GlobalResource,
    TableKey,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ResourceKey {
    pub address: String,
    pub module: String,
    pub struct_name: String,
    pub access_type: AccessType,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TransactionAccessSet {
    pub script_name: String,
    pub reads: Vec<ResourceKey>,
    pub writes: Vec<ResourceKey>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConflictReport {
    pub total_conflicts: usize,
    pub safe_indices: Vec<usize>,
    pub details: Vec<ConflictPair>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConflictPair {
    pub tx_a_index: usize,
    pub tx_b_index: usize,
    pub colliding_resource: ResourceKey,
    pub conflict_type: String,
    pub predicted_outcome: String,
    pub fix_suggestion: Option<String>,
}
