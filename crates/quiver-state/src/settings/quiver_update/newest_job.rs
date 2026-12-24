use super::FailedUpdate;
use crate::arrow_details::page::failed_job;
use crate::domain::{ArrowEntry, DownloadVerb};
use crate::downloads::HostDownloads;
use crate::i18n::Translator;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum NewestJob {
    #[default]
    NoneOfTheRow,
    NothingToTell,
    UpdateFailed(FailedUpdate),
}

impl NewestJob {
    pub fn of(
        entry: &ArrowEntry,
        downloads: &HostDownloads,
        name_of: impl Fn(&str) -> Option<String>,
        tr: &Translator,
    ) -> Self {
        if downloads.latest_job(&entry.namespace).is_none() {
            return Self::NoneOfTheRow;
        }
        let failed = failed_job(downloads, &entry.namespace);
        let update = failed.filter(|job| job.verb == DownloadVerb::Update);
        update.map_or(Self::NothingToTell, |job| {
            Self::UpdateFailed(FailedUpdate::of(job, &entry.name, downloads, name_of, tr))
        })
    }

    pub fn failed_update(&self) -> Option<&FailedUpdate> {
        match self {
            Self::UpdateFailed(failed) => Some(failed),
            Self::NoneOfTheRow | Self::NothingToTell => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{DownloadFailure, DownloadJob, DownloadStage};
    use crate::library::fixtures::plain;
    use DownloadStage::{Cancelled, Done, Downloading, Failed, Installing, Queued};

    const CORE: &str = "github.com/acme/core@stable";
    const OTHER: &str = "github.com/acme/other@stable";
    const CHECKSUM: &str = "a file is not the one the manifest names";

    fn job(
        number: usize,
        stage: DownloadStage,
    ) -> DownloadJob {
        DownloadJob {
            id: number.to_string(),
            namespace: CORE.into(),
            verb: DownloadVerb::Update,
            stage,
            queued_at: format!("2026-12-24T10:0{number}:00Z"),
            failure: (stage == Failed).then(|| DownloadFailure {
                message: CHECKSUM.into(),
                ..DownloadFailure::default()
            }),
            ..DownloadJob::default()
        }
    }

    fn told(
        jobs: Vec<DownloadJob>,
        closed: &[&str],
    ) -> NewestJob {
        let mut downloads = HostDownloads::default();
        downloads.queue.jobs = jobs;
        downloads.closed_failures = closed.iter().map(|id| (*id).to_owned()).collect();
        NewestJob::of(&plain(CORE), &downloads, |_| None, &Translator::default())
    }

    fn failed(number: usize) -> NewestJob {
        NewestJob::UpdateFailed(FailedUpdate {
            job: number.to_string(),
            finished_at: None,
            reason: CHECKSUM.into(),
        })
    }

    #[test]
    fn only_the_newest_job_of_the_row_is_told_and_only_when_it_failed() {
        let first = || job(1, Failed);
        for stage in [Queued, Downloading, Installing, Done, Cancelled] {
            let jobs = vec![job(2, stage), first()];
            assert_eq!(told(jobs, &[]), NewestJob::NothingToTell, "{stage:?}");
        }
        let of_another = |stage| DownloadJob {
            namespace: OTHER.into(),
            ..job(2, stage)
        };
        let switched = DownloadJob {
            verb: DownloadVerb::Switch,
            ..job(2, Failed)
        };
        for (jobs, closed, wanted) in [
            (vec![], &[][..], NewestJob::NoneOfTheRow),
            (vec![of_another(Failed)], &[], NewestJob::NoneOfTheRow),
            (vec![first()], &[], failed(1)),
            (vec![of_another(Done), first()], &[], failed(1)),
            (vec![job(2, Failed), first()], &[], failed(2)),
            (vec![first()], &["1"], NewestJob::NothingToTell),
            (vec![switched, first()], &[], NewestJob::NothingToTell),
        ] {
            assert_eq!(told(jobs.clone(), closed), wanted, "{jobs:?}");
        }
    }
}
