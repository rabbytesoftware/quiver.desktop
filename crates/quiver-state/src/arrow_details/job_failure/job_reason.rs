use super::FailedDependency;
use crate::arrow_details::not_accepted::{Reason, Refusal};
use crate::arrow_details::run_failure::{reason_of, run_that_broke};
use crate::domain::DownloadJob;
use crate::downloads::HostDownloads;
use crate::i18n::Translator;

const NEXT: &str = ", ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobReason {
    Said(String),
    Dependencies(Vec<FailedDependency>),
    NotAccepted(Reason),
}

fn not_accepted(
    job: &DownloadJob,
    parent: Option<&str>,
    name_of: impl Fn(&str) -> Option<String>,
) -> Option<Reason> {
    let failure = job.failure.as_ref()?;
    let refusal = Refusal::of(&failure.code, failure.detail.as_ref())?;
    refusal.reason(parent, name_of)
}

impl JobReason {
    pub fn of(
        job: &DownloadJob,
        downloads: &HostDownloads,
        parent: Option<&str>,
        name_of: impl Fn(&str) -> Option<String>,
    ) -> Self {
        let names = job.failed_dependencies();
        if !names.is_empty() {
            let failed = names.into_iter().map(|namespace| FailedDependency {
                name: name_of(namespace).unwrap_or_else(|| namespace.into()),
                reason: downloads.run_of(job, namespace).and_then(reason_of),
            });
            return Self::Dependencies(failed.collect());
        }
        if let Some(reason) = not_accepted(job, parent, name_of) {
            return Self::NotAccepted(reason);
        }
        let said = || job.failure.as_ref().map(|failure| failure.message.clone());
        let last = run_that_broke(job, downloads.last_return_of(job));
        let reason = last.and_then(reason_of).or_else(said);
        Self::Said(reason.unwrap_or_default())
    }

    pub fn text(
        &self,
        tr: &Translator,
    ) -> String {
        match self {
            Self::Said(said) => said.clone(),
            Self::NotAccepted(reason) => reason.text(tr),
            Self::Dependencies(failed) => {
                let lines: Vec<String> = failed.iter().map(|failed| failed.text(tr)).collect();
                lines.join(NEXT)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::*;
    use crate::domain::{
        example_steps, DownloadFailure, DownloadVerb, LastReturn, Outcome, StepStatus,
    };

    const GAME: &str = "github.com/acme/game@stable";
    const JAVA: &str = "github.com/acme/java@21";
    const NODE: &str = "github.com/acme/node@22";

    fn failed_with(detail: Option<Value>) -> DownloadJob {
        DownloadJob {
            id: "1".into(),
            namespace: GAME.into(),
            verb: DownloadVerb::Switch,
            failure: Some(DownloadFailure {
                code: "dependency_failed".into(),
                message: "a dependency could not be installed".into(),
                detail,
            }),
            ..DownloadJob::default()
        }
    }

    fn run(job_id: &str) -> LastReturn {
        let mut steps = example_steps(&[StepStatus::Failed]);
        steps[0].output = Some("Unpacking\nNo space left\n".into());
        LastReturn {
            job_id: Some(job_id.into()),
            outcome: Outcome::Failed,
            steps,
            ..LastReturn::default()
        }
    }

    #[test]
    fn a_dependency_that_failed_is_named_with_its_own_reason() {
        let name_of = |namespace: &str| (namespace == JAVA).then(|| "Java".to_string());
        let one = Some(json!({"namespaces": [JAVA]}));
        let core = "a dependency could not be installed";
        for (detail, run_at, job_id, expected) in [
            (
                one.clone(),
                JAVA,
                "1",
                "Java couldn't be installed: No space left",
            ),
            (one.clone(), JAVA, "2", "Java couldn't be installed"),
            (one, NODE, "1", "Java couldn't be installed"),
            (
                Some(json!({"namespaces": [JAVA, NODE]})),
                NODE,
                "1",
                "Java couldn't be installed, \
                 github.com/acme/node@22 couldn't be installed: No space left",
            ),
            (Some(json!({"namespaces": []})), JAVA, "1", core),
            (None, JAVA, "1", core),
        ] {
            let mut downloads = HostDownloads::default();
            let runs = [(run_at.to_string(), run(job_id))];
            downloads.last_returns.insert("1".into(), runs.into());
            let reason = JobReason::of(&failed_with(detail.clone()), &downloads, None, name_of);
            let case = format!("{detail:?} {run_at} {job_id}");
            assert_eq!(reason.text(&Translator::default()), expected, "{case}");
        }
    }

    #[test]
    fn a_job_that_an_extension_stops_says_the_same_as_the_refusal() {
        let name_of = |namespace: &str| (namespace == JAVA).then(|| "Java".to_string());
        let failed = |detail: Value| {
            let mut job = failed_with(Some(detail));
            let failure = job.failure.as_mut().unwrap();
            failure.code = "extension_not_accepted".into();
            failure.message = "the arrow this extends does not accept it".into();
            job
        };
        let both = json!({"namespaces": [JAVA], "problems": [{"rule": "ui_not_allowed"}]});
        for (detail, parent, expected) in [
            (
                both.clone(),
                None,
                "the arrow this extends does not accept it",
            ),
            (
                both,
                Some(JAVA),
                "Java doesn't accept it: it has an interface",
            ),
            (json!({}), None, "the arrow this extends does not accept it"),
        ] {
            let downloads = HostDownloads::default();
            let reason = JobReason::of(&failed(detail), &downloads, parent, name_of);
            assert_eq!(reason.text(&Translator::default()), expected);
        }
    }
}
