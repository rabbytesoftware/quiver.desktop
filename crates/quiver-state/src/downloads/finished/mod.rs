mod clock;
mod result;

pub use clock::Clock;
pub use result::FinishedResult;

use super::tile::tile_of;
use crate::arrow_details::banner::Action;
use crate::arrow_details::invoke::StartRequest;
use crate::domain::{ArrowEntry, DownloadJob, DownloadVerb};
use crate::downloads::HostDownloads;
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
        entry: Option<&ArrowEntry>,
    ) -> Option<Self> {
        let last = downloads.last_return_of(job, entry);
        Some(Self {
            result: FinishedResult::of(job, last)?,
            tile: tile_of(job, entry),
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
