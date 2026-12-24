use std::collections::HashSet;

use super::PendingMove;
use crate::domain::{DownloadJob, DownloadProgress, DownloadQueue, DownloadStage};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostDownloads {
    pub queue: DownloadQueue,
    pub progress: Option<DownloadProgress>,
    pub moving: Option<PendingMove>,
    pub closed_failures: HashSet<String>,
}

impl HostDownloads {
    pub fn active_job(
        &self,
        namespace: &str,
    ) -> Option<&DownloadJob> {
        self.queue
            .jobs
            .iter()
            .find(|job| job.stage.is_active() && job.concerns(namespace))
    }

    pub fn failed_job(
        &self,
        namespace: &str,
    ) -> Option<&DownloadJob> {
        self.queue
            .jobs
            .iter()
            .filter(|job| job.concerns(namespace))
            .max_by(|a, b| a.queued_at.cmp(&b.queued_at))
            .filter(|job| job.stage == DownloadStage::Failed)
            .filter(|job| !self.closed_failures.contains(&job.id))
    }

    pub fn was_the_last_to_run(
        &self,
        job: &DownloadJob,
    ) -> bool {
        let others = self.queue.jobs.iter();
        !others
            .filter(|other| other.has_run_its_steps() && other.concerns(&job.namespace))
            .any(|other| other.finished_at > job.finished_at)
    }

    pub fn is_paused(
        &self,
        job: &DownloadJob,
    ) -> bool {
        self.queue.paused && job.is_front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(
        id: &str,
        stage: DownloadStage,
        queued_at: &str,
    ) -> DownloadJob {
        DownloadJob {
            id: id.into(),
            namespace: "a@stable".into(),
            stage,
            queued_at: queued_at.into(),
            ..DownloadJob::default()
        }
    }

    fn downloads(jobs: Vec<DownloadJob>) -> HostDownloads {
        HostDownloads {
            queue: DownloadQueue {
                paused: false,
                jobs,
            },
            ..HostDownloads::default()
        }
    }

    #[test]
    fn a_failure_shows_until_it_is_closed_or_tried_again() {
        let failed = job("1", DownloadStage::Failed, "2026-12-23T10:00:00Z");
        let mut shown = downloads(vec![failed.clone()]);
        assert_eq!(shown.failed_job("a@stable"), Some(&failed));
        assert_eq!(shown.failed_job("b@stable"), None);
        shown.closed_failures.insert("1".into());
        assert_eq!(shown.failed_job("a@stable"), None);

        let again = job("2", DownloadStage::Queued, "2026-12-23T11:00:00Z");
        let retried = downloads(vec![again.clone(), failed]);
        assert_eq!(retried.failed_job("a@stable"), None);
        assert_eq!(retried.active_job("a@stable"), Some(&again));
    }

    #[test]
    fn a_job_ran_last_until_another_of_its_arrow_ran_later() {
        let ended = |stage, at: &str| DownloadJob {
            finished_at: Some(at.into()),
            ..job(at, stage, "")
        };
        let (early, late) = ("2026-12-23T10:00:00Z", "2026-12-23T11:00:00Z");
        let failed = ended(DownloadStage::Failed, early);
        let of_another = DownloadJob {
            namespace: "b@stable".into(),
            ..ended(DownloadStage::Done, late)
        };
        for (other, was_last) in [
            (ended(DownloadStage::Done, late), false),
            (ended(DownloadStage::Cancelled, late), true),
            (job("2", DownloadStage::Installing, late), true),
            (of_another, true),
        ] {
            let downloads = downloads(vec![failed.clone(), other.clone()]);
            assert_eq!(
                downloads.was_the_last_to_run(&failed),
                was_last,
                "{other:?}"
            );
        }
    }

    #[test]
    fn only_the_front_is_paused_when_the_queue_is() {
        let at = |position| DownloadJob {
            position,
            ..DownloadJob::default()
        };
        let mut paused = downloads(vec![]);
        paused.queue.paused = true;
        let answers = [Some(0), Some(1), None].map(|position| paused.is_paused(&at(position)));
        assert_eq!(answers, [true, false, false]);
    }
}
