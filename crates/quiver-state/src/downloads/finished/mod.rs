mod clock;
mod result;

pub use clock::Clock;
pub use result::FinishedResult;

use super::tile::{entry_of, tile_of};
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
        row: impl Fn(&str) -> Option<ArrowEntry>,
    ) -> Option<Self> {
        let entry = entry_of(job, &row);
        Some(Self {
            result: FinishedResult::of(job, downloads)?,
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
                to: selector_of(&self.job.namespace).to_string(),
            },
        };
        Some(StartRequest::new(host, &self.job.namespace, action))
    }
}
