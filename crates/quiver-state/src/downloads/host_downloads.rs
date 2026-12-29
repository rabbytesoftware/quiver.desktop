use super::tile::{entry_of, tile_of};
use super::{OutsideArrows, PendingMove, PrintedLines, UnderWay};
use crate::arrow_details::release_variables::is_self_arrow;
use crate::domain::{ArrowEntry, DownloadJob, DownloadStage, DownloadVerb, LastReturn};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostDownloads {
    pub is_known: bool,
    pub has_failed: bool,
    pub jobs: Vec<DownloadJob>,
    pub moving: Option<PendingMove>,
    pub outside: OutsideArrows,
    pub printed: PrintedLines,
    pub under_way: UnderWay,
}

impl HostDownloads {
    pub fn name_of_job(
        &self,
        id: &str,
        row: impl Fn(&str) -> Option<ArrowEntry>,
    ) -> Option<String> {
        let job = self.jobs.iter().find(|job| job.id == id)?;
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
        self.jobs.iter().filter(|job| job.stage.is_active())
    }

    pub fn verb_of(
        &self,
        run: &LastReturn,
    ) -> Option<DownloadVerb> {
        let is_it = |last: &LastReturn| {
            last.execution_id.is_some() && last.execution_id == run.execution_id
        };
        let mut jobs = self.jobs.iter();
        let job = jobs.find(|job| job.last.as_ref().is_some_and(is_it));
        job.map(|job| job.verb)
    }

    pub fn run_to_read(&self) -> Option<(String, LastReturn)> {
        let is_unread = |(_, last): &(&String, &LastReturn)| self.printed.is_to_read(last);
        let (row, last) = self.under_way.returns().find(is_unread)?;
        Some((row.clone(), last.clone()))
    }

    pub fn awaits_reason_of(
        &self,
        last: &LastReturn,
    ) -> bool {
        self.printed.is_to_read(last) && self.under_way.returns().any(|(_, known)| known == last)
    }

    pub fn is_installing_quiver(&self) -> bool {
        let mut jobs = self.jobs.iter();
        jobs.any(|job| job.stage == DownloadStage::Installing && is_self_arrow(&job.namespace))
    }

    pub(super) fn end_accepted_move(
        &mut self,
        row: &str,
    ) {
        let is_over = |moving: &PendingMove| moving.is_accepted && moving.job_id == row;
        self.moving = self.moving.take().filter(|moving| !is_over(moving));
    }

    pub(super) fn follow_runs(&mut self) {
        self.jobs = self.under_way.jobs();
        let has_arrived = |moving: &PendingMove| {
            let job = self.jobs.iter().find(|job| job.id == moving.job_id);
            job.is_none_or(|job| job.position == Some(moving.position))
        };
        self.moving = self.moving.take().filter(|moving| !has_arrived(moving));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(
        namespace: &str,
        stage: DownloadStage,
    ) -> DownloadJob {
        DownloadJob {
            id: namespace.into(),
            namespace: namespace.into(),
            stage,
            ..DownloadJob::default()
        }
    }

    fn downloads(jobs: Vec<DownloadJob>) -> HostDownloads {
        HostDownloads {
            jobs,
            ..HostDownloads::default()
        }
    }

    #[test]
    fn a_job_that_has_ended_is_no_longer_the_active_one_of_its_arrow() {
        let (done, again) = (
            job("a@stable", DownloadStage::Failed),
            job("a@stable", DownloadStage::Waiting),
        );
        assert_eq!(downloads(vec![done.clone()]).active_job("a@stable"), None);
        let retried = downloads(vec![done, again.clone()]);
        assert_eq!(retried.active_job("a@stable"), Some(&again));
        assert_eq!(retried.active_job("b@stable"), None);
    }

    #[test]
    fn quiver_is_installed_only_while_the_steps_of_its_own_job_run() {
        const OWN: &str = "github.com/rabbytesoftware/quiver.desktop@stable";
        for (job, expected) in [
            (job(OWN, DownloadStage::Installing), true),
            (job(OWN, DownloadStage::Downloading), false),
            (job(OWN, DownloadStage::Done), false),
            (job("a@stable", DownloadStage::Installing), false),
        ] {
            let downloads = downloads(vec![job.clone()]);
            assert_eq!(downloads.is_installing_quiver(), expected, "{job:?}");
        }
    }
}
