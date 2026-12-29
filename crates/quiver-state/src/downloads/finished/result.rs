use crate::domain::{DownloadJob, DownloadStage, DownloadVerb};
use crate::downloads::HostDownloads;
use crate::i18n::en::arrow_page::downloads;
use crate::i18n::Key;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FinishedResult {
    Installed,
    Updated,
    Switched,
    Failed(Option<String>),
}

fn reason_of(
    job: &DownloadJob,
    downloads: &HostDownloads,
) -> Option<String> {
    let last = job.last.as_ref();
    let last = last.filter(|last| !downloads.awaits_reason_of(last))?;
    downloads.printed.reason_of(last)
}

impl FinishedResult {
    pub(super) fn of(
        job: &DownloadJob,
        downloads: &HostDownloads,
    ) -> Option<Self> {
        match (job.stage, job.verb) {
            (DownloadStage::Done, DownloadVerb::Install) => Some(Self::Installed),
            (DownloadStage::Done, DownloadVerb::Update) => Some(Self::Updated),
            (DownloadStage::Done, DownloadVerb::Switch) => Some(Self::Switched),
            (DownloadStage::Failed, _) => Some(Self::Failed(reason_of(job, downloads))),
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
