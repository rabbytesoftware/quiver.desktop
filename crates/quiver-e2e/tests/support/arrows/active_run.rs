use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct ActiveRun {
    pub pid: Option<u32>,
}
