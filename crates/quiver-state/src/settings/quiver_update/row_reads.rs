mod read_row;

use super::FailedUpdate;
use crate::domain::LastReturn;

pub use read_row::ReadRow;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RowReads {
    newest: u64,
    row: Option<ReadRow>,
    has_failed: bool,
    at_failure: Option<(String, String)>,
    over: Vec<LastReturn>,
    newest_job: Option<String>,
}

impl RowReads {
    pub fn of_another_visit(&self) -> Self {
        Self {
            newest: self.newest,
            ..Self::default()
        }
    }

    pub fn begin(&mut self) -> u64 {
        self.newest += 1;
        self.newest
    }

    pub fn is_newest(
        &self,
        number: u64,
    ) -> bool {
        self.newest == number
    }

    pub fn row(&self) -> Option<&ReadRow> {
        self.row.as_ref()
    }

    pub fn has_failed(&self) -> bool {
        self.has_failed
    }

    pub fn answered(
        &mut self,
        row: Option<ReadRow>,
        failed: Option<&FailedUpdate>,
    ) {
        self.has_failed = row.is_none();
        let Some(row) = row else {
            return;
        };
        if let Some(failed) = failed {
            let known = self.commit_at(failed);
            let is_known = known.is_some_and(|commit| !commit.is_empty());
            let commit = row.commit.clone();
            self.at_failure = match is_known {
                true => self.at_failure.take(),
                false => Some((failed.job.clone(), commit)),
            };
        }
        self.end_run_before_a_move(&row);
        self.row = Some(row);
        self.end_run_of(failed);
    }

    pub fn after(
        self,
        other: &Self,
    ) -> Self {
        Self {
            newest: self.newest.max(other.newest),
            ..self
        }
    }

    pub fn end(
        &mut self,
        run: &LastReturn,
    ) {
        if !self.has_ended(run) {
            self.over.push(run.clone());
        }
    }

    pub fn end_the_run_without_a_job(&mut self) {
        let run = self.last_run().filter(|run| run.job_id.is_none());
        if let Some(run) = run.cloned() {
            self.end(&run);
        }
    }

    pub fn end_runs_but_that_of(
        &mut self,
        job: &str,
    ) {
        self.newest_job = Some(job.to_owned());
    }

    pub fn is_over(
        &self,
        run: &LastReturn,
    ) -> bool {
        let names_a_job = run.job_id.is_some();
        let is_of_an_older_job =
            names_a_job && self.newest_job.is_some() && run.job_id != self.newest_job;
        is_of_an_older_job || self.has_ended(run)
    }

    fn has_ended(
        &self,
        run: &LastReturn,
    ) -> bool {
        let is_same = |over: &LastReturn| {
            let has_its_id = run.execution_id.is_some() && over.execution_id == run.execution_id;
            has_its_id || over == run
        };
        self.over.iter().any(is_same)
    }

    fn last_run(&self) -> Option<&LastReturn> {
        self.row.as_ref()?.last_run.as_ref()
    }

    fn end_run_before_a_move(
        &mut self,
        row: &ReadRow,
    ) {
        let before = self.row.as_ref();
        let left = before.filter(|before| row.has_moved_from(&before.commit));
        if let Some(run) = left.and_then(|before| before.last_run.clone()) {
            self.end(&run);
        }
    }

    fn end_run_of(
        &mut self,
        failed: Option<&FailedUpdate>,
    ) {
        let Some(failed) = failed.filter(|failed| self.was_updated_since(failed)) else {
            return;
        };
        let run = self.last_run().filter(|run| run.is_of(&failed.job));
        if let Some(run) = run.cloned() {
            self.end(&run);
        }
    }

    pub fn was_updated_since(
        &self,
        failed: &FailedUpdate,
    ) -> bool {
        let Some(row) = &self.row else {
            return false;
        };
        let commit = self.commit_at(failed);
        row.was_installed_after(failed.finished_at)
            || commit.is_some_and(|commit| row.has_moved_from(commit))
    }

    fn commit_at(
        &self,
        failed: &FailedUpdate,
    ) -> Option<&str> {
        let (job, commit) = self.at_failure.as_ref()?;
        (*job == failed.job).then_some(commit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn failed(job: &str) -> FailedUpdate {
        FailedUpdate {
            job: job.into(),
            finished_at: Some(100),
            reason: "nope".into(),
        }
    }

    fn row(
        commit: &str,
        installed_at: i64,
    ) -> Option<ReadRow> {
        Some(ReadRow {
            commit: commit.into(),
            installed_at: Some(installed_at),
            ..ReadRow::default()
        })
    }

    #[test]
    fn a_row_was_updated_since_a_job_by_its_commit_or_by_its_time() {
        for (reads, was_updated) in [
            (vec![], false),
            (vec![None], false),
            (vec![row("a1", 1)], false),
            (vec![row("a1", 1), row("a1", 1)], false),
            (vec![row("a1", 1), row("", 1)], false),
            (vec![row("a1", 1), row("b2", 1)], true),
            (vec![row("a1", 1), row("b2", 1), row("b2", 1)], true),
            (vec![row("", 1), row("a1", 1)], false),
            (vec![row("", 1), row("a1", 1), row("b2", 1)], true),
            (vec![row("a1", 100)], false),
            (vec![row("a1", 101)], true),
        ] {
            let failed = failed("1");
            let mut kept = RowReads::default();
            for read in reads.clone() {
                kept.answered(read, Some(&failed));
            }
            assert_eq!(kept.was_updated_since(&failed), was_updated, "{reads:?}");
        }
    }

    #[test]
    fn a_later_job_starts_from_the_commit_that_is_there_then() {
        let mut kept = RowReads::default();
        for (commit, job) in [("a1", "1"), ("b2", "2")] {
            kept.answered(row(commit, 1), Some(&failed(job)));
        }
        assert!(!kept.was_updated_since(&failed("2")));
    }
}
