use super::card::name_of;
use crate::arrow_details::banner::Action;
use crate::arrow_details::invoke::StartRequest;
use crate::domain::{ArrowEntry, DownloadJob, DownloadStage, DownloadVerb};
use crate::i18n::en::arrow_page::downloads;
use crate::i18n::Key;
use crate::namespace::selector_of;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FinishedResult {
    Installed,
    Updated,
    Switched,
    Failed { message: String },
}

impl FinishedResult {
    fn of(job: &DownloadJob) -> Option<Self> {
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

#[derive(Debug, Clone, PartialEq)]
pub struct FinishedDownload {
    pub job: DownloadJob,
    pub name: String,
    pub icon: Option<String>,
    pub banner: Option<String>,
    pub result: FinishedResult,
}

impl FinishedDownload {
    pub fn of(
        job: &DownloadJob,
        entry: Option<&ArrowEntry>,
    ) -> Option<Self> {
        Some(Self {
            result: FinishedResult::of(job)?,
            name: name_of(entry, &job.namespace),
            icon: entry.and_then(|entry| entry.icon.clone()),
            banner: entry.and_then(|entry| entry.banner.clone()),
            job: job.clone(),
        })
    }

    pub fn try_again(&self) -> Option<StartRequest> {
        if !matches!(self.result, FinishedResult::Failed { .. }) {
            return None;
        }
        let action = match self.job.verb {
            DownloadVerb::Install => Action::Install,
            DownloadVerb::Update => Action::Update,
            DownloadVerb::Switch => Action::Switch {
                to: selector_of(self.job.switch_to.as_deref()?).to_string(),
            },
        };
        Some(StartRequest::new(&self.job.namespace, action))
    }
}
