mod clock;
mod result;

pub use clock::Clock;
pub use result::FinishedResult;

use super::tile::{entry_of, tile_of};
use crate::arrow_details::banner::Action;
use crate::arrow_details::invoke::StartRequest;
use crate::arrow_details::job_failure::JobReason;
use crate::domain::{ArrowEntry, DownloadJob, DownloadVerb};
use crate::downloads::HostDownloads;
use crate::extensions::parent_of;
use crate::namespace::selector_of;
use crate::tile::TileInput;

#[derive(Debug, Clone, PartialEq)]
pub struct FinishedDownload {
    pub job: DownloadJob,
    pub tile: TileInput,
    pub result: FinishedResult,
}

impl FinishedDownload {
    pub fn of(
        job: &DownloadJob,
        downloads: &HostDownloads,
        row: impl Fn(&str) -> Option<ArrowEntry>,
    ) -> Option<Self> {
        let name_of = |namespace: &str| row(namespace).map(|entry| entry.name);
        let entry = entry_of(job, &row);
        let extends = entry.as_ref().and_then(|entry| entry.extends.as_ref());
        let recorded = entry.as_ref().and_then(|entry| entry.parent.as_deref());
        let parent = parent_of(recorded, extends);
        let reason = || JobReason::of(job, downloads, parent, name_of);
        Some(Self {
            result: FinishedResult::of(job, reason)?,
            tile: tile_of(job, entry.as_ref(), &downloads.outside, &row),
            job: job.clone(),
        })
    }

    pub fn try_again(
        &self,
        host: &str,
    ) -> Option<StartRequest> {
        if !matches!(self.result, FinishedResult::Failed(_)) {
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
