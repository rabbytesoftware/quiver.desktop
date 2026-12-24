use crate::arrow_details::run_failure::{reason_of, run_that_broke};
use crate::domain::{DownloadJob, DownloadStage, DownloadVerb, LastReturn};
use crate::i18n::en::arrow_page::downloads;
use crate::i18n::Key;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FinishedResult {
    Installed,
    Updated,
    Switched,
    Failed { message: String },
}

fn why_it_failed(
    job: &DownloadJob,
    last: Option<&LastReturn>,
) -> String {
    let said = || job.failure.as_ref().map(|failure| failure.message.clone());
    run_that_broke(job, last)
        .and_then(reason_of)
        .or_else(said)
        .unwrap_or_default()
}

impl FinishedResult {
    pub(super) fn of(
        job: &DownloadJob,
        last: Option<&LastReturn>,
    ) -> Option<Self> {
        match (job.stage, job.verb) {
            (DownloadStage::Done, DownloadVerb::Install) => Some(Self::Installed),
            (DownloadStage::Done, DownloadVerb::Update) => Some(Self::Updated),
            (DownloadStage::Done, DownloadVerb::Switch) => Some(Self::Switched),
            (DownloadStage::Failed, _) => Some(Self::Failed {
                message: why_it_failed(job, last),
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
