use super::{DownloadStage, DownloadVerb};
use crate::domain::LastReturn;
use crate::namespace::is_row_of;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DownloadJob {
    pub id: String,
    pub namespace: String,
    pub verb: DownloadVerb,
    pub target_ref: String,
    pub stage: DownloadStage,
    pub position: Option<u32>,
    pub received: u64,
    pub total: Option<u64>,
    pub rate: Option<u64>,
    pub seconds_left: Option<u64>,
    pub finished_at: Option<i64>,
    pub last: Option<LastReturn>,
}

impl DownloadJob {
    pub fn is_front(&self) -> bool {
        self.position == Some(0)
    }

    pub fn concerns(
        &self,
        namespace: &str,
    ) -> bool {
        is_row_of(&self.namespace, namespace)
    }
}
