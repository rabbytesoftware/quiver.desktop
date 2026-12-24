use super::FailedUpdate;
use crate::domain::{ArrowEntry, DownloadJob, DownloadStage, DownloadVerb};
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
        job: &DownloadJob,
        entry: &ArrowEntry,
        downloads: &HostDownloads,
        name_of: impl Fn(&str) -> Option<String>,
        tr: &Translator,
    ) -> Self {
        let has_failed = job.stage == DownloadStage::Failed && job.verb == DownloadVerb::Update;
        let is_closed = downloads.closed_failures.contains(&job.id);
        let is_busy = downloads.active_job(&entry.namespace).is_some();
        if !has_failed || is_closed || is_busy {
            return Self::NothingToTell;
        }
        let failed = FailedUpdate::of(job, &entry.name, downloads, name_of, tr);
        Self::UpdateFailed(failed)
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
    use crate::domain::DownloadFailure;
    use crate::library::fixtures::plain;
    use DownloadStage::{Cancelled, Done, Downloading, Failed, Installing, Queued};

    const CORE: &str = "github.com/acme/core@stable";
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
            failure: (stage == Failed).then(|| DownloadFailure {
                message: CHECKSUM.into(),
                ..DownloadFailure::default()
            }),
            ..DownloadJob::default()
        }
    }

    #[test]
    fn only_an_update_that_failed_is_told_until_it_is_closed_or_the_row_is_busy() {
        let failed = || {
            NewestJob::UpdateFailed(FailedUpdate {
                job: "1".into(),
                finished_at: None,
                reason: CHECKSUM.into(),
            })
        };
        let switched = DownloadJob {
            verb: DownloadVerb::Switch,
            ..job(1, Failed)
        };
        let nothing = || NewestJob::NothingToTell;
        let mut cases = vec![
            (job(1, Failed), vec![], &[][..], failed()),
            (job(1, Failed), vec![job(2, Done)], &["2"], failed()),
            (job(1, Failed), vec![], &["1"], nothing()),
            (job(1, Failed), vec![job(2, Queued)], &[], nothing()),
            (switched, vec![], &[], nothing()),
        ];
        for stage in [Queued, Downloading, Installing, Done, Cancelled] {
            cases.push((job(1, stage), vec![], &[], nothing()));
        }
        for (newest, others, closed, wanted) in cases {
            let mut downloads = HostDownloads::default();
            downloads.queue.jobs = [vec![newest.clone()], others].concat();
            downloads.closed_failures = closed.iter().map(|id| (*id).to_owned()).collect();
            let (entry, tr) = (plain(CORE), Translator::default());
            let told = NewestJob::of(&newest, &entry, &downloads, |_| None, &tr);
            assert_eq!(told, wanted, "{newest:?} {closed:?}");
        }
    }
}
