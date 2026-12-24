use super::tile::tile_of;
use super::{job_buttons, CardStage, DownloadFacts, HostDownloads, JobButton, JobStep};
use crate::domain::{ArrowEntry, DownloadJob, DownloadVerb};
use crate::tile::TileInput;

#[derive(Debug, Clone, PartialEq)]
pub struct DownloadCard {
    pub job_id: String,
    pub namespace: String,
    pub tile: TileInput,
    pub verb: DownloadVerb,
    pub version: String,
    pub stage: CardStage,
    pub facts: DownloadFacts,
    pub step: Option<JobStep>,
    pub buttons: Vec<JobButton>,
    pub is_moving: bool,
}

impl DownloadCard {
    pub fn of(
        job: &DownloadJob,
        downloads: &HostDownloads,
        entry: Option<&ArrowEntry>,
    ) -> Self {
        let paused = downloads.is_paused(job);
        let stage = CardStage::of(job, paused);
        let run = entry
            .and_then(|entry| entry.active_run.as_ref())
            .filter(|_| stage == CardStage::Installing);
        Self {
            job_id: job.id.clone(),
            namespace: job.namespace.clone(),
            tile: tile_of(job, entry),
            verb: job.verb,
            version: job.target_ref.clone(),
            stage,
            facts: DownloadFacts::of(job, downloads.progress.as_ref(), paused),
            step: run.and_then(JobStep::of),
            buttons: job_buttons(job, paused),
            is_moving: downloads
                .moving
                .as_ref()
                .is_some_and(|moving| moving.job_id == job.id),
        }
    }

    pub fn can_be_moved(&self) -> bool {
        self.stage != CardStage::Installing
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
            let card = DownloadCard::of(&job, &HostDownloads::default(), None);
            assert_eq!(card.can_be_moved(), can_be_moved, "{stage:?}");
        }
    }
}
