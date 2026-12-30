use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct ArrowRequirement {
    pub cpu_cores: f64,
    pub memory_gb: f64,
    pub disk_gb: f64,
}
