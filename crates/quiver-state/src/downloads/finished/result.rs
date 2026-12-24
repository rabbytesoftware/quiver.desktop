use crate::domain::{DownloadJob, DownloadStage, DownloadVerb};
use crate::i18n::en::arrow_page::downloads;
use crate::i18n::Key;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FinishedResult {
    Installed,
    Updated,
    Switched,
    Failed { message: String },
}

impl FinishedResult {
    pub(super) fn of(job: &DownloadJob) -> Option<Self> {
        match (job.stage, job.verb) {
            (DownloadStage::Done, DownloadVerb::Install) => Some(Self::Installed),
            (DownloadStage::Done, DownloadVerb::Update) => Some(Self::Updated),
            (DownloadStage::Done, DownloadVerb::Switch) => Some(Self::Switched),
            (DownloadStage::Failed, _) => Some(Self::Failed {
                message: job
                    .failure
                    .as_ref()
                    .map(|failure| failure.message.clone())
                    .unwrap_or_default(),
            }),
            _ => None,
        }
    }

    pub fn label(&self) -> Key {
        match self {
            Self::Installed => downloads::FINISHED_INSTALLED,
            Self::Updated => downloads::FINISHED_UPDATED,
            Self::Switched => downloads::FINISHED_SWITCHED,
            Self::Failed { .. } => downloads::FINISHED_FAILED,
        }
    }
}
