use super::tile::{address_shown, entry_of, tile_of};
use super::{job_buttons, share_of, CardJob, DownloadFacts, HostDownloads, JobButton, JobStep};
use crate::domain::{ArrowEntry, DownloadJob};
use crate::tile::TileInput;

const WHOLE: f32 = 1.0;

#[derive(Debug, Clone, PartialEq)]
pub struct DownloadCard {
    pub job_id: String,
    pub namespace: String,
    pub address: String,
    pub tile: TileInput,
    pub version: String,
    pub job: CardJob,
    pub facts: DownloadFacts,
    pub step: Option<JobStep>,
    pub buttons: Vec<JobButton>,
    pub is_moving: bool,
}

impl DownloadCard {
    pub fn of(
        job: &DownloadJob,
        downloads: &HostDownloads,
        row: impl Fn(&str) -> Option<ArrowEntry>,
        name_of: impl Fn(&str) -> String,
    ) -> Self {
        let paused = downloads.is_paused(job);
        let card_job = CardJob::of(job, paused, name_of);
        let entry = entry_of(job, &row);
        let run = entry
            .as_ref()
            .and_then(|entry| entry.active_run.as_ref())
            .filter(|_| card_job.has_started() && card_job.waits_for.is_none());
        Self {
            job_id: job.id.clone(),
            namespace: job.namespace.clone(),
            address: address_shown(job, entry.as_ref(), &downloads.outside),
            tile: tile_of(job, entry.as_ref(), &downloads.outside, row),
            version: job.target_ref.clone(),
            job: card_job,
            facts: DownloadFacts::of(job, downloads.progress.as_ref(), paused),
            step: run.and_then(JobStep::of),
            buttons: job_buttons(job, paused),
            is_moving: downloads
                .moving
                .as_ref()
                .is_some_and(|moving| moving.job_id == job.id),
        }
    }

    pub fn reach(&self) -> Option<f32> {
        let share = share_of(self.facts.received, self.facts.total);
        share.or_else(|| self.job.waits_for.as_ref().map(|_| WHOLE))
    }

    pub fn can_be_moved(&self) -> bool {
        !self.job.has_started()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::DownloadStage;

    #[test]
    fn a_card_moves_until_its_steps_have_started() {
        for (stage, can_be_moved) in [
            (DownloadStage::Queued, true),
            (DownloadStage::Downloading, true),
            (DownloadStage::Installing, false),
        ] {
            let job = DownloadJob {
                stage,
                ..DownloadJob::default()
            };
            let card = DownloadCard::of(&job, &HostDownloads::default(), |_| None, str::to_owned);
            assert_eq!(card.can_be_moved(), can_be_moved, "{stage:?}");
        }
    }
}
