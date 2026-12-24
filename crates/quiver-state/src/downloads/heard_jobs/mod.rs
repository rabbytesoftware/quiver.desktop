mod heard_row;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use self::heard_row::HeardRow;
use crate::console::frames::parse_rfc3339_ms;
use crate::domain::DownloadJob;
use crate::namespace::is_row_of;

const NOT_HEARD_YET: u64 = u64::MAX;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeardJobs {
    rows: Arc<BTreeMap<String, HeardRow>>,
    was_active: Arc<BTreeMap<String, bool>>,
    last_rank: u64,
}

fn rows_of(job: &DownloadJob) -> impl Iterator<Item = &String> {
    [Some(&job.namespace), job.switch_to.as_ref()]
        .into_iter()
        .flatten()
}

fn is_active_in(
    queue: &[DownloadJob],
    id: &str,
) -> bool {
    let mut jobs = queue.iter();
    jobs.any(|job| job.id == id && job.stage.is_active())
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
        self.remember_what_is_active(queue);
        if !queue.is_empty() {
            self.forget_what_decides_nothing(queue);
        }
    }

    fn remember_what_is_active(
        &mut self,
        queue: &[DownloadJob],
    ) {
        let has_changed =
            |job: &&DownloadJob| self.was_active.get(&job.id) != Some(&job.stage.is_active());
        let changed: Vec<_> = queue.iter().filter(has_changed).collect();
        if changed.is_empty() {
            return;
        }
        let stages = changed.iter();
        let stages = stages.map(|job| (job.id.clone(), job.stage.is_active()));
        Arc::make_mut(&mut self.was_active).extend(stages);
    }

    fn forget_what_decides_nothing(
        &mut self,
        queue: &[DownloadJob],
    ) {
        let mut decides: BTreeSet<_> = queue.iter().map(|job| job.id.as_str()).collect();
        decides.extend(self.rows.values().filter_map(HeardRow::newest));
        if self
            .was_active
            .keys()
            .all(|id| decides.contains(id.as_str()))
        {
            return;
        }
        let mut rows = self.rows.clone();
        for heard in Arc::make_mut(&mut rows).values_mut() {
            heard.ranks.retain(|id, _| decides.contains(id.as_str()));
        }
        let was_active = Arc::make_mut(&mut self.was_active);
        was_active.retain(|id, _| decides.contains(id.as_str()));
        self.rows = rows;
    }

    pub fn newest<'a>(
        &self,
        queue: &'a [DownloadJob],
        row: &str,
    ) -> Option<&'a DownloadJob> {
        let order = |job: &&DownloadJob| (self.rank(job, row), parse_rfc3339_ms(&job.queued_at));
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
        let begun = self.heard_of(row).map(|heard| heard.last_begun);
        begun.max().unwrap_or_default()
    }

    fn heard_of<'a>(
        &'a self,
        row: &'a str,
    ) -> impl Iterator<Item = &'a HeardRow> {
        let rows = self.rows.iter();
        rows.filter(move |(heard, _)| is_row_of(heard, row))
            .map(|(_, heard)| heard)
    }

    fn rank(
        &self,
        job: &DownloadJob,
        row: &str,
    ) -> u64 {
        let ranks = self
            .heard_of(row)
            .filter_map(|heard| heard.ranks.get(&job.id));
        ranks.max().copied().unwrap_or(NOT_HEARD_YET)
    }

    fn is_outlived(
        &self,
        job: &DownloadJob,
        row: &str,
    ) -> bool {
        let rank = self.rank(job, row);
        let mut ranks = self.heard_of(row).flat_map(|heard| heard.ranks.values());
        ranks.any(|other| *other > rank)
    }

    fn begun<'a>(
        &self,
        queue: &'a [DownloadJob],
    ) -> Vec<&'a DownloadJob> {
        let has_begun = |job: &&DownloadJob| match self.was_active.get(&job.id) {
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
        let has_ended = |job: &&DownloadJob| {
            self.was_active.get(&job.id) == Some(&true) && !job.stage.is_active()
        };
        let mut ended: Vec<_> = queue.iter().filter(has_ended).collect();
        ended.sort_by_key(|job| job.finished_at.as_deref().and_then(parse_rfc3339_ms));
        ended
    }

    fn end(
        &mut self,
        job: &DownloadJob,
        queue: &[DownloadJob],
    ) {
        self.last_rank += 1;
        for row in rows_of(job) {
            let Some(heard) = Arc::make_mut(&mut self.rows).get_mut(row) else {
                continue;
            };
            let newest = heard.newest();
            if newest.is_some_and(|newest| is_active_in(queue, newest)) {
                continue;
            }
            heard.ranks.insert(job.id.clone(), self.last_rank);
        }
    }

    fn begin(
        &mut self,
        job: &DownloadJob,
    ) {
        self.last_rank += 1;
        for row in rows_of(job) {
            let rows = Arc::make_mut(&mut self.rows);
            let heard = rows.entry(row.clone()).or_default();
            heard.ranks.insert(job.id.clone(), self.last_rank);
            heard.last_begun = self.last_rank;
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

    #[test]
    fn a_switch_that_ends_last_is_the_newest_of_the_row_that_waits_for_nothing() {
        let switch = |stage| DownloadJob {
            switch_to: Some("a@nightly".into()),
            ..job("switch", 1, stage)
        };
        let of_nightly = |stage| DownloadJob {
            namespace: "a@nightly".into(),
            ..job("nightly", 2, stage)
        };
        let waiting = || job("stable", 3, Queued);
        let queues = [
            vec![switch(Downloading), of_nightly(Queued)],
            vec![switch(Downloading), of_nightly(Failed), waiting()],
            vec![switch(Failed), of_nightly(Failed), waiting()],
        ];
        let (heard, last) = (heard(&queues), &queues[2]);
        let newest = [ROW, "a@nightly"].map(|row| heard.newest(last, row).unwrap().id.as_str());
        assert_eq!(newest, ["stable", "switch"]);
    }

    #[test]
    fn a_copy_shares_what_was_heard() {
        let heard = heard(&[vec![job("a", 1, Failed)]]);
        let copy = heard.clone();
        assert!(Arc::ptr_eq(&heard.rows, &copy.rows));
        assert!(Arc::ptr_eq(&heard.was_active, &copy.was_active));
    }

    #[test]
    fn it_grows_with_the_rows_and_not_with_every_job_that_was_there() {
        let ids = ["a", "b", "c", "d"];
        let queues: Vec<_> = ids.map(|id| vec![job(id, 1, Failed)]).into();
        let heard = heard(&queues);
        let kept: Vec<_> = heard.was_active.keys().collect();
        assert_eq!(kept, ["d"]);
        assert_eq!(heard.rows[ROW].ranks, BTreeMap::from([("d".into(), 4)]));
    }

    #[test]
    fn a_core_without_a_queue_for_a_while_changes_no_order() {
        let both = || vec![job("a", 2, Failed), job("b", 1, Failed)];
        let queues = [vec![job("a", 2, Failed)], both(), vec![], both()];
        assert_eq!(newest_after(&queues).as_deref(), Some("b"));
    }

    #[test]
    fn a_message_that_tells_nothing_new_copies_nothing() {
        let queue = [job("a", 1, Failed)];
        let mut heard = heard(&[queue.to_vec()]);
        let copy = heard.clone();
        heard.hear(&queue);
        assert!(Arc::ptr_eq(&heard.rows, &copy.rows));
        assert!(Arc::ptr_eq(&heard.was_active, &copy.was_active));
    }
}
