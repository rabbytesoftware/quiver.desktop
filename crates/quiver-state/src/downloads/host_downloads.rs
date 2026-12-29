use std::collections::{BTreeMap, HashMap, HashSet};

use super::tile::{entry_of, tile_of};
use super::{HeardJobs, OutsideArrows, PendingMove, UnderWay};
use crate::arrow_details::release_variables::is_self_arrow;
use crate::console::frames::parse_rfc3339_ms;
use crate::domain::{
    ArrowEntry, DownloadJob, DownloadProgress, DownloadQueue, DownloadStage, LastReturn,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostDownloads {
    pub is_known: bool,
    pub has_failed: bool,
    pub queue: DownloadQueue,
    pub heard: HeardJobs,
    pub progress: Option<DownloadProgress>,
    pub moving: Option<PendingMove>,
    pub closed_failures: HashSet<String>,
    pub last_returns: HashMap<String, BTreeMap<String, LastReturn>>,
    pub outside: OutsideArrows,
    pub under_way: UnderWay,
}

fn moment(at: Option<&str>) -> Option<i64> {
    parse_rfc3339_ms(at?)
}

impl HostDownloads {
    pub fn name_of_job(
        &self,
        id: &str,
        row: impl Fn(&str) -> Option<ArrowEntry>,
    ) -> Option<String> {
        let job = self.queue.jobs.iter().find(|job| job.id == id)?;
        let entry = entry_of(job, &row);
        Some(tile_of(job, entry.as_ref(), &self.outside, row).name)
    }

    pub fn active_job(
        &self,
        namespace: &str,
    ) -> Option<&DownloadJob> {
        self.active_jobs().find(|job| job.concerns(namespace))
    }

    pub fn active_jobs(&self) -> impl Iterator<Item = &DownloadJob> {
        let jobs = self.queue.jobs.iter();
        jobs.filter(|job| job.stage.is_active())
    }

    pub fn latest_job(
        &self,
        namespace: &str,
    ) -> Option<&DownloadJob> {
        self.heard.newest(&self.queue.jobs, namespace)
    }

    pub fn failed_job(
        &self,
        namespace: &str,
    ) -> Option<&DownloadJob> {
        self.latest_job(namespace)
            .filter(|job| job.stage == DownloadStage::Failed)
            .filter(|job| !self.closed_failures.contains(&job.id))
    }

    pub fn was_the_last_to_run(
        &self,
        job: &DownloadJob,
    ) -> bool {
        let ended = moment(job.finished_at.as_deref());
        let others = self.queue.jobs.iter();
        !others
            .filter(|other| other.has_run_its_steps() && other.concerns(&job.namespace))
            .any(|other| moment(other.finished_at.as_deref()) > ended)
    }

    pub fn last_return_of(
        &self,
        job: &DownloadJob,
    ) -> Option<&LastReturn> {
        self.last_returns.get(&job.id)?.values().next()
    }

    pub fn run_of(
        &self,
        job: &DownloadJob,
        row: &str,
    ) -> Option<&LastReturn> {
        let last = self.last_returns.get(&job.id)?.get(row);
        last.filter(|last| last.is_of(&job.id))
    }

    pub fn is_installing_quiver(&self) -> bool {
        let mut jobs = self.queue.jobs.iter();
        jobs.any(|job| job.stage == DownloadStage::Installing && is_self_arrow(&job.namespace))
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
    fn times_are_compared_as_moments_and_not_as_text() {
        let ended = |id: &str, at: &str| DownloadJob {
            finished_at: Some(at.into()),
            ..job(id, DownloadStage::Done, at)
        };
        for (early, late) in [
            ("2026-12-23T10:00:00.12Z", "2026-12-23T10:00:00.123Z"),
            ("2026-12-23T10:00:00Z", "2026-12-23T10:00:00.5Z"),
            ("2026-12-23T12:00:00+02:00", "2026-12-23T11:00:00Z"),
            ("2026-12-23T09:00:00Z", "2026-12-23T08:00:00-03:00"),
        ] {
            let (first, last) = (ended("1", early), ended("2", late));
            let downloads = downloads(vec![last.clone(), first.clone()]);
            let answers = [&first, &last].map(|job| downloads.was_the_last_to_run(job));
            assert_eq!(answers, [false, true], "{early} {late}");
            assert_eq!(downloads.latest_job("a@stable"), Some(&last), "{early}");
        }
    }

    #[test]
    fn quiver_is_installed_only_while_the_steps_of_its_own_job_run() {
        let of = |namespace: &str, stage| DownloadJob {
            namespace: namespace.into(),
            ..job("1", stage, "")
        };
        const OWN: &str = "github.com/rabbytesoftware/quiver.desktop@stable";
        for (job, expected) in [
            (of(OWN, DownloadStage::Installing), true),
            (of(OWN, DownloadStage::Downloading), false),
            (of(OWN, DownloadStage::Done), false),
            (of("a@stable", DownloadStage::Installing), false),
        ] {
            let downloads = downloads(vec![job.clone()]);
            assert_eq!(downloads.is_installing_quiver(), expected, "{job:?}");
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
