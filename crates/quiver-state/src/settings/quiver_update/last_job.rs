use super::{is_same_release, number_of};
use crate::arrow_details::page::{failed_job, reason_of_job};
use crate::domain::{ArrowEntry, DownloadVerb, LastReturn};
use crate::downloads::HostDownloads;
use crate::i18n::en::arrow_page::failed_tries;
use crate::i18n::{Params, Translator};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum LastJob {
    #[default]
    Unknown,
    NothingToTell,
    Failed {
        id: String,
        target: String,
        reason: String,
    },
}

impl LastJob {
    pub fn of(
        entry: &ArrowEntry,
        downloads: &HostDownloads,
        last_run: Option<&LastReturn>,
        tr: &Translator,
    ) -> Self {
        let jobs = &downloads.queue.jobs;
        let failed = failed_job(downloads, &entry.namespace);
        let Some(job) = failed.filter(|job| job.verb == DownloadVerb::Update) else {
            let is_known = jobs.iter().any(|job| job.concerns(&entry.namespace));
            return match is_known && failed.is_none() {
                true => Self::NothingToTell,
                false => Self::Unknown,
            };
        };
        Self::Failed {
            id: job.id.clone(),
            target: job.target_ref.clone(),
            reason: reason_of_job(job, last_run, tr).unwrap_or_else(|| {
                let named = Params::new().with("name", entry.name.as_str());
                tr.t_with(failed_tries::UPDATE, &named)
            }),
        }
    }

    pub fn failed_id(&self) -> Option<String> {
        match self {
            Self::Failed { id, .. } => Some(id.clone()),
            Self::Unknown | Self::NothingToTell => None,
        }
    }

    pub fn failure_at(
        &self,
        installed: &str,
        available: Option<&str>,
    ) -> Option<&str> {
        let Self::Failed { target, reason, .. } = self else {
            return None;
        };
        let is_still_ahead = available.is_some_and(|available| is_same_release(available, target));
        let is_reached =
            is_same_release(target, installed) || (!is_still_ahead && is_newer(installed, target));
        (!is_reached).then_some(reason)
    }
}

fn is_newer(
    installed: &str,
    target: &str,
) -> bool {
    let (installed, target) = (order_of(installed), order_of(target));
    installed.is_some() && target.is_some() && installed > target
}

fn order_of(release: &str) -> Option<(Vec<u64>, bool, Vec<u64>)> {
    let mut rest = number_of(release).split(['.', '-']).peekable();
    let mut numbers = Vec::new();
    while let Some(number) = rest.peek().and_then(|part| part.parse().ok()) {
        numbers.push(number);
        rest.next();
    }
    let is_final = rest.peek().is_none();
    let of_the_rest = rest.flat_map(|part| part.split(|letter: char| !letter.is_ascii_digit()));
    let of_the_rest = of_the_rest.filter_map(|digits| digits.parse().ok());
    (!numbers.is_empty()).then(|| (numbers, is_final, of_the_rest.collect()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        example_steps, DownloadFailure, DownloadJob, DownloadStage, Outcome, StepStatus,
    };
    use crate::library::fixtures::plain;
    use DownloadStage::{Cancelled, Done, Downloading, Failed, Installing, Queued};

    const CORE: &str = "github.com/acme/core@stable";
    const OTHER: &str = "github.com/acme/other@stable";
    const CHECKSUM: &str = "a file is not the one the manifest names";

    fn failure(
        code: &str,
        message: &str,
    ) -> Option<DownloadFailure> {
        Some(DownloadFailure {
            code: code.into(),
            message: message.into(),
            detail: None,
        })
    }

    fn job(
        number: usize,
        stage: DownloadStage,
    ) -> DownloadJob {
        DownloadJob {
            id: number.to_string(),
            namespace: CORE.into(),
            verb: DownloadVerb::Update,
            target_ref: "v2".into(),
            stage,
            queued_at: format!("2026-12-24T10:0{number}:00Z"),
            failure: failure("checksum_mismatch", CHECKSUM).filter(|_| stage == Failed),
            ..DownloadJob::default()
        }
    }

    fn told(
        jobs: Vec<DownloadJob>,
        closed: &[&str],
        last_run: Option<&LastReturn>,
    ) -> LastJob {
        let mut downloads = HostDownloads::default();
        downloads.queue.jobs = jobs;
        downloads.closed_failures = closed.iter().map(|id| (*id).to_owned()).collect();
        let entry = ArrowEntry {
            name: "Core".into(),
            ..plain(CORE)
        };
        LastJob::of(&entry, &downloads, last_run, &Translator::default())
    }

    fn failed(
        id: &str,
        reason: &str,
    ) -> LastJob {
        LastJob::Failed {
            id: id.into(),
            target: "v2".into(),
            reason: reason.into(),
        }
    }

    #[test]
    fn only_the_newest_job_of_the_row_is_told_and_only_when_it_failed() {
        let first = || job(1, Failed);
        for stage in [Queued, Downloading, Installing, Done, Cancelled] {
            let jobs = vec![job(2, stage), first()];
            assert_eq!(told(jobs, &[], None), LastJob::NothingToTell, "{stage:?}");
        }
        let of_another = DownloadJob {
            namespace: OTHER.into(),
            ..job(2, Failed)
        };
        let done_by_another = DownloadJob {
            namespace: OTHER.into(),
            ..job(2, Done)
        };
        let switched = DownloadJob {
            verb: DownloadVerb::Switch,
            ..job(2, Failed)
        };
        for (jobs, closed, wanted) in [
            (vec![], &[][..], LastJob::Unknown),
            (vec![of_another], &[], LastJob::Unknown),
            (vec![first()], &[], failed("1", CHECKSUM)),
            (vec![done_by_another, first()], &[], failed("1", CHECKSUM)),
            (vec![job(2, Failed), first()], &[], failed("2", CHECKSUM)),
            (vec![first()], &["1"], LastJob::NothingToTell),
            (vec![switched, first()], &[], LastJob::Unknown),
        ] {
            assert_eq!(told(jobs.clone(), closed, None), wanted, "{jobs:?}");
        }
    }

    #[test]
    fn a_job_says_what_the_page_of_an_arrow_says() {
        let mut steps = example_steps(&[StepStatus::Failed]);
        steps[0].error = Some("exit status 1".into());
        let run = LastReturn {
            outcome: Outcome::Failed,
            steps,
            ..LastReturn::default()
        };
        let step = failure("step_failed", "a step of the arrow failed");
        for (failure, reason) in [
            (failure("checksum_mismatch", CHECKSUM), CHECKSUM),
            (step, "a step of the arrow failed: exit status 1"),
            (None, "Couldn't update Core"),
        ] {
            let job = DownloadJob {
                failure,
                ..job(1, Failed)
            };
            assert_eq!(told(vec![job], &[], Some(&run)), failed("1", reason));
        }
    }

    #[test]
    fn a_failure_is_over_once_the_row_was_updated_since() {
        let told = |target: &str, installed: &str, available: Option<&str>| {
            let failed = LastJob::Failed {
                id: "1".into(),
                target: target.into(),
                reason: CHECKSUM.into(),
            };
            failed.failure_at(installed, available).is_some()
        };
        for (target, installed, available, is_told) in [
            ("v2", "v1", Some("v2"), true),
            ("v2", "v1", None, true),
            ("v2", "v1.9.10", None, true),
            ("v2", "v2", None, false),
            ("v2", "github.com/acme/core@v2", None, false),
            ("v2", "v2.0.1", None, false),
            ("v2", "v10", Some("v11"), false),
            ("v2", "v3", Some("v2"), true),
            ("nightly-2026-12-23", "nightly-2026-12-24", None, false),
            ("nightly-2026-12-24", "nightly-2026-12-23", None, true),
            ("v2.0.0-rc1", "v3", None, false),
            ("v2.0.0-rc1", "v2.0.0", None, false),
            ("v2.0.0-rc9", "v2.0.0-rc10", None, false),
            ("v2.0.0-rc10", "v2.0.0-rc9", None, true),
            ("v2.0.0", "v2.0.0-rc1", None, true),
            ("4fd1", "9ab2", None, true),
        ] {
            let case = format!("{target} at {installed} with {available:?}");
            assert_eq!(told(target, installed, available), is_told, "{case}");
        }
        assert_eq!(LastJob::NothingToTell.failure_at("v1", None), None);
    }
}
