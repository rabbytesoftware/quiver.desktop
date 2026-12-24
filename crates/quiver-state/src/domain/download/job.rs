use super::{DownloadFailure, DownloadStage, DownloadVerb};
use crate::namespace::is_row_of;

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
}

impl DownloadJob {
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
