use crate::arrow_details::run_failure::reason_of;
use crate::domain::{DownloadJob, DownloadStage, DownloadVerb};
use crate::i18n::en::arrow_page::downloads;
use crate::i18n::Key;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FinishedResult {
    Installed,
    Updated,
    Switched,
    Failed(Option<String>),
}

impl FinishedResult {
    pub(super) fn of(job: &DownloadJob) -> Option<Self> {
        match (job.stage, job.verb) {
            (DownloadStage::Done, DownloadVerb::Install) => Some(Self::Installed),
            (DownloadStage::Done, DownloadVerb::Update) => Some(Self::Updated),
            (DownloadStage::Done, DownloadVerb::Switch) => Some(Self::Switched),
            (DownloadStage::Failed, _) => Some(Self::Failed(job.last.as_ref().and_then(reason_of))),
            _ => None,
        }
    }

    pub fn label(&self) -> Key {
        match self {
            Self::Installed => downloads::FINISHED_INSTALLED,
            Self::Updated => downloads::FINISHED_UPDATED,
            Self::Switched => downloads::FINISHED_SWITCHED,
            Self::Failed(_) => downloads::FINISHED_FAILED,
        }
    }
}
