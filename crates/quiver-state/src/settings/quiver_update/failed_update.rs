use super::{InstalledRow, Release};
use crate::arrow_details::job_failure::JobReason;
use crate::console::frames::parse_rfc3339_ms;
use crate::domain::DownloadJob;
use crate::downloads::HostDownloads;
use crate::i18n::en::arrow_page::failed_tries;
use crate::i18n::{Params, Translator};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedUpdate {
    pub job: String,
    pub target: Release,
    pub finished_at: Option<i64>,
    pub reason: String,
}

impl FailedUpdate {
    pub fn of(
        job: &DownloadJob,
        name: &str,
        downloads: &HostDownloads,
        name_of: impl Fn(&str) -> Option<String>,
        tr: &Translator,
    ) -> Self {
        let reason = JobReason::of(job, downloads, name_of).text(tr);
        let failed_line = || tr.t_with(failed_tries::UPDATE, &Params::new().with("name", name));
        Self {
            job: job.id.clone(),
            target: Release::named(&job.target_ref),
            finished_at: job.finished_at.as_deref().and_then(parse_rfc3339_ms),
            reason: match reason.is_empty() {
                true => failed_line(),
                false => reason,
            },
        }
    }

    pub fn is_over(
        &self,
        installed: &Release,
        row: &InstalledRow,
        available: Option<&Release>,
    ) -> bool {
        let is_still_ahead = available.is_some_and(|available| available.is_same_as(&self.target));
        let has_passed_it = installed.is_newer_than(&self.target) && !is_still_ahead;
        !row.is_behind
            || row.is_installed_after(self.finished_at)
            || installed.is_same_as(&self.target)
            || has_passed_it
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{example_steps, DownloadFailure, LastReturn, Outcome, StepStatus};

    const CHECKSUM: &str = "a file is not the one the manifest names";
    const STEP: &str = "a step of the arrow failed";
    const ID: &str = "1";

    fn failed_run(job: Option<&str>) -> LastReturn {
        let mut steps = example_steps(&[StepStatus::Failed]);
        steps[0].error = Some("exit status 1".into());
        LastReturn {
            job_id: job.map(Into::into),
            outcome: Outcome::Failed,
            steps,
            ..LastReturn::default()
        }
    }

    #[test]
    fn it_says_what_its_own_run_said_or_else_what_core_says_of_the_job() {
        for (code, message, run_of, reason) in [
            ("checksum_mismatch", CHECKSUM, Some(ID), CHECKSUM),
            ("step_failed", STEP, Some(ID), "exit status 1"),
            ("step_failed", STEP, Some("2"), STEP),
            ("step_failed", STEP, None, STEP),
            ("interrupted", "", None, "Couldn't update Core"),
        ] {
            let job = DownloadJob {
                id: ID.into(),
                failure: Some(DownloadFailure {
                    code: code.into(),
                    message: message.into(),
                    detail: None,
                }),
                ..DownloadJob::default()
            };
            let mut downloads = HostDownloads::default();
            let runs = [("core".to_owned(), failed_run(run_of))];
            downloads.last_returns.insert(ID.into(), runs.into());
            let tr = Translator::default();
            let failed = FailedUpdate::of(&job, "Core", &downloads, |_| None, &tr);
            assert_eq!(failed.reason, reason, "{code} {run_of:?}");
        }
    }

    fn failed_at(target: &str) -> FailedUpdate {
        FailedUpdate {
            job: ID.into(),
            target: Release::named(target),
            finished_at: Some(100),
            reason: CHECKSUM.into(),
        }
    }

    fn installed_at(moment: i64) -> InstalledRow {
        InstalledRow {
            installed_at: Some(moment),
            ..InstalledRow::unread()
        }
    }

    #[test]
    fn a_release_with_a_number_is_over_once_the_row_has_reached_it() {
        for (target, installed, available, is_over) in [
            ("v2", "v1", Some("v2"), false),
            ("v2", "v1", None, false),
            ("v2", "v2", None, true),
            ("v2", "v3", None, true),
            ("v2", "v10", Some("v11"), true),
            ("v2", "v3", Some("v2"), false),
            ("v2.0.1+3", "v2.0.1", None, false),
            ("v2.0.0", "v2.0.1+3", None, true),
            ("main", "stable", None, false),
            ("nightly-latest", "nightly-latest", None, false),
        ] {
            let available = available.map(Release::named);
            let installed = Release::named(installed);
            let row = InstalledRow::unread();
            let told = failed_at(target).is_over(&installed, &row, available.as_ref());
            assert_eq!(
                told, is_over,
                "{target} at {installed:?} with {available:?}"
            );
        }
    }

    #[test]
    fn a_tag_that_moves_is_over_when_the_row_was_installed_since_or_is_behind_nothing() {
        let current = InstalledRow {
            is_behind: false,
            ..InstalledRow::unread()
        };
        for (row, is_over) in [
            (installed_at(99), false),
            (installed_at(100), false),
            (installed_at(101), true),
            (InstalledRow::unread(), false),
            (current, true),
        ] {
            for (target, installed) in [("nightly-latest", "nightly-latest"), ("main", "stable")] {
                let installed = Release::named(installed);
                let told = failed_at(target).is_over(&installed, &row, None);
                assert_eq!(told, is_over, "{row:?} {target}");
            }
        }
        let unknown = FailedUpdate {
            finished_at: None,
            ..failed_at("nightly-latest")
        };
        let installed = Release::named("nightly-latest");
        assert!(!unknown.is_over(&installed, &installed_at(101), None));
    }
}
