use serde_json::Value;

use super::{DownloadFailure, DownloadStage, DownloadVerb};
use crate::namespace::is_row_of;

const STEP_FAILED: &str = "step_failed";
const DEPENDENCY_FAILED: &str = "dependency_failed";
const NAMESPACES: &str = "namespaces";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DownloadJob {
    pub id: String,
    pub namespace: String,
    pub verb: DownloadVerb,
    pub target_ref: String,
    pub stage: DownloadStage,
    pub position: Option<u32>,
    pub files: u32,
    pub received: u64,
    pub total: Option<u64>,
    pub queued_at: String,
    pub switch_to: Option<String>,
    pub failure: Option<DownloadFailure>,
    pub finished_at: Option<String>,
    pub waiting_for: Option<String>,
}

impl DownloadJob {
    pub fn has_failed_step(&self) -> bool {
        let failure = self.failure.as_ref();
        failure.is_some_and(|failure| failure.code == STEP_FAILED)
    }

    pub fn failed_dependencies(&self) -> Vec<&str> {
        let failure = self.failure.as_ref();
        let failure = failure.filter(|failure| failure.code == DEPENDENCY_FAILED);
        let named = failure
            .and_then(|failure| failure.detail.as_ref())
            .and_then(|detail| detail.get(NAMESPACES))
            .and_then(Value::as_array);
        let named = named.into_iter().flatten();
        named.filter_map(Value::as_str).collect()
    }

    pub fn rows_with_its_run(&self) -> Vec<&str> {
        if !self.has_failed_step() {
            return self.failed_dependencies();
        }
        let rows = std::iter::once(&self.namespace).chain(&self.switch_to);
        rows.map(String::as_str).collect()
    }

    pub fn has_run_its_steps(&self) -> bool {
        self.stage == DownloadStage::Done || self.has_failed_step()
    }

    pub fn is_front(&self) -> bool {
        self.position == Some(0)
    }

    pub fn concerns(
        &self,
        namespace: &str,
    ) -> bool {
        is_row_of(&self.namespace, namespace) || self.switch_to.as_deref() == Some(namespace)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_switch_concerns_the_row_it_leaves_and_the_row_it_makes() {
        let job = DownloadJob {
            namespace: "a@stable".into(),
            switch_to: Some("a@nightly".into()),
            ..DownloadJob::default()
        };
        assert!(job.concerns("a@stable") && job.concerns("a@nightly"));
        assert!(!job.concerns("a@beta"));
    }

    #[test]
    fn a_job_concerns_the_arrow_that_is_named_without_a_version() {
        let job = DownloadJob {
            namespace: "github.com/a/b@v2".into(),
            ..DownloadJob::default()
        };
        assert!(job.concerns("github.com/a/b"));
        assert!(!job.concerns("github.com/a/bc"));
    }

    #[test]
    fn a_job_that_is_done_or_failed_at_a_step_has_run_its_steps() {
        use DownloadStage::{Cancelled, Done, Failed, Installing};
        for (stage, code, has_run) in [
            (Done, None, true),
            (Failed, Some("step_failed"), true),
            (Failed, Some("checksum_mismatch"), false),
            (Failed, None, false),
            (Cancelled, None, false),
            (Installing, None, false),
        ] {
            let job = DownloadJob {
                stage,
                failure: code.map(|code| DownloadFailure {
                    code: code.into(),
                    ..DownloadFailure::default()
                }),
                ..DownloadJob::default()
            };
            assert_eq!(job.has_run_its_steps(), has_run, "{stage:?} {code:?}");
        }
    }

    #[test]
    fn only_position_zero_is_the_front() {
        let at = |position| DownloadJob {
            position,
            ..DownloadJob::default()
        };
        assert_eq!(
            [None, Some(0), Some(1)].map(|p| at(p).is_front()),
            [false, true, false]
        );
    }
}
