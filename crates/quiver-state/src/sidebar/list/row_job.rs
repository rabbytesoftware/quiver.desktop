use crate::arrow_details::StatusGlyph;
use crate::domain::DownloadJob;
use crate::downloads::{CardJob, DownloadFacts, HostDownloads};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowJob {
    pub card: CardJob,
    pub facts: DownloadFacts,
}

impl RowJob {
    pub(super) fn of(
        job: &DownloadJob,
        downloads: &HostDownloads,
    ) -> Self {
        let paused = downloads.is_paused(job);
        Self {
            card: CardJob::of(job, paused, str::to_owned),
            facts: DownloadFacts::of(job, downloads.progress.as_ref(), paused),
        }
    }

    pub(super) fn glyph(&self) -> StatusGlyph {
        self.card.stage.glyph()
    }
}
