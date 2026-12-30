#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropTarget {
    Now,
    Before(String),
    After(String),
}

impl DropTarget {
    pub fn is_beside(
        &self,
        job_id: &str,
    ) -> bool {
        match self {
            Self::Before(id) | Self::After(id) => id == job_id,
            Self::Now => false,
        }
    }
}
