mod heard_job;

use std::collections::BTreeMap;

use self::heard_job::HeardJob;
use crate::console::frames::parse_rfc3339_ms;
use crate::domain::DownloadJob;

const NOT_HEARD_YET: u64 = u64::MAX;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeardJobs {
    jobs: BTreeMap<String, HeardJob>,
    last_rank: u64,
}

impl HeardJobs {
    pub fn hear(
        &mut self,
        queue: &[DownloadJob],
    ) {
        for job in self.ended(queue) {
            self.end(job, queue);
        }
        for job in self.begun(queue) {
            self.begin(job);
        }
        for job in queue {
            self.keep(job);
        }
    }

    pub fn newest<'a>(
        &self,
        queue: &'a [DownloadJob],
        row: &str,
    ) -> Option<&'a DownloadJob> {
        let order = |job: &&DownloadJob| (self.rank(job), parse_rfc3339_ms(&job.queued_at));
        let of_the_row = || queue.iter().filter(|job| job.concerns(row));
        let newest = of_the_row().max_by_key(order)?;
        if self.is_outlived(newest, row) {
            let active = of_the_row().filter(|job| job.stage.is_active());
            return active.max_by_key(order);
        }
        Some(newest)
    }

    pub fn last_begun(
        &self,
        row: &str,
    ) -> u64 {
        let begun = self.of_row(row).map(|heard| heard.begun);
        begun.max().unwrap_or_default()
    }

    fn of_row<'a>(
        &'a self,
        row: &'a str,
    ) -> impl Iterator<Item = &'a HeardJob> {
        let heard = self.jobs.values();
        heard.filter(move |heard| heard.job.concerns(row))
    }

    fn rank(
        &self,
        job: &DownloadJob,
    ) -> u64 {
        let heard = self.jobs.get(&job.id);
        heard.map_or(NOT_HEARD_YET, |heard| heard.rank)
    }

    fn is_outlived(
        &self,
        job: &DownloadJob,
        row: &str,
    ) -> bool {
        let rank = self.rank(job);
        self.of_row(row).any(|heard| heard.rank > rank)
    }

    fn was_active(
        &self,
        job: &DownloadJob,
    ) -> Option<bool> {
        let heard = self.jobs.get(&job.id)?;
        Some(heard.job.stage.is_active())
    }

    fn begun<'a>(
        &self,
        queue: &'a [DownloadJob],
    ) -> Vec<&'a DownloadJob> {
        let has_begun = |job: &&DownloadJob| match self.was_active(job) {
            Some(was_active) => !was_active && job.stage.is_active(),
            None => true,
        };
        let mut begun: Vec<_> = queue.iter().filter(has_begun).collect();
        begun.sort_by_key(|job| parse_rfc3339_ms(&job.queued_at));
        begun
    }

    fn ended<'a>(
        &self,
        queue: &'a [DownloadJob],
    ) -> Vec<&'a DownloadJob> {
        let has_ended =
            |job: &&DownloadJob| self.was_active(job) == Some(true) && !job.stage.is_active();
        let mut ended: Vec<_> = queue.iter().filter(has_ended).collect();
        ended.sort_by_key(|job| job.finished_at.as_deref().and_then(parse_rfc3339_ms));
        ended
    }

    fn end(
        &mut self,
        job: &DownloadJob,
        queue: &[DownloadJob],
    ) {
        let newest = self
            .of_row(&job.namespace)
            .max_by_key(|heard| heard.rank)
            .map(|heard| &heard.job.id);
        let is_newest_active = queue
            .iter()
            .any(|other| Some(&other.id) == newest && other.stage.is_active());
        if is_newest_active {
            return;
        }
        self.last_rank += 1;
        if let Some(heard) = self.jobs.get_mut(&job.id) {
            heard.rank = self.last_rank;
        }
    }

    fn begin(
        &mut self,
        job: &DownloadJob,
    ) {
        self.last_rank += 1;
        let begun = HeardJob {
            job: job.clone(),
            begun: self.last_rank,
            rank: self.last_rank,
        };
        self.jobs.insert(job.id.clone(), begun);
    }

    fn keep(
        &mut self,
        job: &DownloadJob,
    ) {
        if let Some(heard) = self.jobs.get_mut(&job.id) {
            heard.job = job.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::DownloadStage;
    use DownloadStage::{Cancelled, Downloading, Failed, Queued};

    const ROW: &str = "a@stable";

    fn job(
        id: &str,
        minute: usize,
        stage: DownloadStage,
    ) -> DownloadJob {
        DownloadJob {
            id: id.into(),
            namespace: ROW.into(),
            queued_at: format!("2026-12-24T10:{minute:02}:00Z"),
            stage,
            ..DownloadJob::default()
        }
    }

    fn heard(queues: &[Vec<DownloadJob>]) -> HeardJobs {
        let mut heard = HeardJobs::default();
        for queue in queues {
            heard.hear(queue);
        }
        heard
    }

    fn newest_after(queues: &[Vec<DownloadJob>]) -> Option<String> {
        let newest = heard(queues).newest(queues.last()?, ROW).cloned();
        newest.map(|job| job.id)
    }

    #[test]
    fn the_time_counts_only_among_jobs_that_are_heard_at_once() {
        for (queues, wanted) in [
            (vec![vec![]], None),
            (
                vec![vec![job("a", 2, Failed), job("b", 1, Failed)]],
                Some("a"),
            ),
            (
                vec![
                    vec![job("a", 2, Failed)],
                    vec![job("a", 2, Failed), job("b", 1, Failed)],
                ],
                Some("b"),
            ),
            (vec![vec![], vec![job("a", 1, Failed)]], Some("a")),
        ] {
            assert_eq!(newest_after(&queues).as_deref(), wanted, "{queues:?}");
        }
    }

    #[test]
    fn a_job_that_ends_after_the_newest_one_is_the_newest() {
        let both = || vec![job("a", 1, Downloading), job("b", 2, Queued)];
        for (later, wanted) in [
            (vec![vec![job("a", 1, Downloading)]], Some("a")),
            (
                vec![vec![job("a", 1, Downloading)], vec![job("a", 1, Failed)]],
                Some("a"),
            ),
            (vec![vec![job("a", 1, Failed)]], Some("a")),
            (
                vec![vec![job("a", 1, Failed), job("b", 2, Queued)]],
                Some("b"),
            ),
            (
                vec![
                    vec![job("a", 1, Downloading), job("b", 2, Cancelled)],
                    vec![job("a", 1, Failed), job("b", 2, Cancelled)],
                ],
                Some("a"),
            ),
            (
                vec![
                    vec![job("a", 1, Failed), job("b", 2, Queued)],
                    vec![job("a", 1, Failed), job("b", 2, Failed)],
                    vec![job("a", 1, Failed)],
                ],
                None,
            ),
        ] {
            let queues = [vec![both()], later].concat();
            assert_eq!(newest_after(&queues).as_deref(), wanted, "{queues:?}");
        }
    }

    #[test]
    fn a_job_that_runs_again_has_begun_again() {
        let failed = || vec![job("a", 1, Failed), job("b", 2, Failed)];
        let again = vec![job("a", 1, Queued), job("b", 2, Failed)];
        assert_eq!(newest_after(&[failed(), again]).as_deref(), Some("a"));
    }

    #[test]
    fn the_jobs_of_other_rows_count_for_nothing() {
        let other = DownloadJob {
            namespace: "b@stable".into(),
            ..job("b", 2, Failed)
        };
        let queues = [vec![job("a", 1, Failed)], vec![job("a", 1, Failed), other]];
        assert_eq!(newest_after(&queues).as_deref(), Some("a"));
        let heard = heard(&queues);
        let begun = [ROW, "b@stable", "c@stable"].map(|row| heard.last_begun(row));
        assert_eq!(begun, [1, 2, 0]);
    }

    #[test]
    fn only_a_job_that_begins_counts_as_begun() {
        let both = |first, second| vec![job("a", 1, first), job("b", 2, second)];
        for (later, wanted) in [
            (both(Downloading, Cancelled), 2),
            (both(Failed, Queued), 2),
            (both(Failed, Failed), 2),
            (vec![], 2),
            (vec![job("c", 0, Failed)], 3),
        ] {
            let heard = heard(&[both(Downloading, Queued), later.clone()]);
            assert_eq!(heard.last_begun(ROW), wanted, "{later:?}");
        }
    }
}
