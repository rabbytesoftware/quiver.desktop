use crate::arrow_details::job_failure::JobReason;
use crate::console::frames::parse_rfc3339_ms;
use crate::domain::DownloadJob;
use crate::downloads::HostDownloads;
use crate::i18n::en::arrow_page::failed_tries;
use crate::i18n::{Params, Translator};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedUpdate {
    pub job: String,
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
        let reason = JobReason::of(job, downloads, None, name_of).text(tr);
        let failed_line = || tr.t_with(failed_tries::UPDATE, &Params::new().with("name", name));
        Self {
            job: job.id.clone(),
            finished_at: job.finished_at.as_deref().and_then(parse_rfc3339_ms),
            reason: match reason.is_empty() {
                true => failed_line(),
                false => reason,
            },
        }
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
}
