#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingMove {
    pub job_id: String,
    pub position: u32,
    pub is_accepted: bool,
}
