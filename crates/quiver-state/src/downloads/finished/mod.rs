mod result;

pub use result::FinishedResult;

use super::card::name_of;
use crate::arrow_details::banner::Action;
use crate::arrow_details::invoke::StartRequest;
use crate::domain::{ArrowEntry, DownloadJob, DownloadVerb};
use crate::namespace::selector_of;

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

    pub fn try_again(
        &self,
        host: &str,
    ) -> Option<StartRequest> {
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
        Some(StartRequest::new(host, &self.job.namespace, action))
    }
}
