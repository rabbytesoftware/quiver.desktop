use std::collections::BTreeMap;

use crate::console::frames::parse_rfc3339_ms;
use crate::domain::DownloadJob;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeardJobs {
    was_active: BTreeMap<String, bool>,
    newest: Option<String>,
}

impl HeardJobs {
    pub fn begun<'a>(
        &self,
        jobs: &[&'a DownloadJob],
    ) -> Option<&'a DownloadJob> {
        let has_begun = |job: &DownloadJob| match self.was_active.get(&job.id) {
            Some(was_active) => !was_active && job.stage.is_active(),
            None => true,
        };
        let begun = jobs.iter().copied().filter(|job| has_begun(job));
        begun.max_by_key(|job| parse_rfc3339_ms(&job.queued_at))
    }

    pub fn newest_among<'a>(
        &self,
        jobs: &[&'a DownloadJob],
    ) -> Option<&'a DownloadJob> {
        let is_newest = |job: &&DownloadJob| Some(&job.id) == self.newest.as_ref();
        let newest = jobs.iter().copied().find(is_newest);
        let still_active = newest.filter(|job| job.stage.is_active());
        self.begun(jobs)
            .or(still_active)
            .or_else(|| self.ended(jobs))
            .or(newest)
            .or_else(|| jobs.iter().copied().find(|job| job.stage.is_active()))
    }

    pub fn hear(
        &mut self,
        jobs: &[&DownloadJob],
    ) {
        if let Some(newest) = self.newest_among(jobs) {
            self.newest = Some(newest.id.clone());
        }
        let stages = jobs
            .iter()
            .map(|job| (job.id.clone(), job.stage.is_active()));
        self.was_active.extend(stages);
    }

    fn ended<'a>(
        &self,
        jobs: &[&'a DownloadJob],
    ) -> Option<&'a DownloadJob> {
        let was_active = |job: &DownloadJob| self.was_active.get(&job.id) == Some(&true);
        let has_ended = |job: &&DownloadJob| was_active(job) && !job.stage.is_active();
        let ended = jobs.iter().copied().filter(has_ended);
        ended.max_by_key(|job| job.finished_at.as_deref().and_then(parse_rfc3339_ms))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::DownloadStage;
    use DownloadStage::{Cancelled, Downloading, Failed, Queued};

    fn job(
        id: &str,
        minute: usize,
        stage: DownloadStage,
    ) -> DownloadJob {
        DownloadJob {
            id: id.into(),
            queued_at: format!("2026-12-24T10:{minute:02}:00Z"),
            stage,
            ..DownloadJob::default()
        }
    }

    fn newest_after(queues: &[Vec<DownloadJob>]) -> Option<String> {
        let mut heard = HeardJobs::default();
        let mut newest = None;
        for queue in queues {
            let jobs: Vec<&DownloadJob> = queue.iter().collect();
            newest = heard.newest_among(&jobs).map(|job| job.id.clone());
            heard.hear(&jobs);
        }
        newest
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
}
