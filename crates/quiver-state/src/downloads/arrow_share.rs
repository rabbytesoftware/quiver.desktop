use super::{share_of, CardStage, HostDownloads};

impl HostDownloads {
    pub fn arrow_share(
        &self,
        namespace: &str,
    ) -> Option<f32> {
        let job = self.active_job(namespace)?;
        match CardStage::of(job) {
            CardStage::Downloading | CardStage::Paused => share_of(job.received, job.total),
            CardStage::Waiting | CardStage::Installing => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{DownloadJob, DownloadStage};

    #[test]
    fn a_share_is_told_until_the_steps_begin() {
        for (stage, share) in [
            (DownloadStage::Waiting, None),
            (DownloadStage::Downloading, Some(0.5)),
            (DownloadStage::Paused, Some(0.5)),
            (DownloadStage::Installing, None),
        ] {
            let downloads = HostDownloads {
                jobs: vec![DownloadJob {
                    namespace: "github.com/a/b@v1".into(),
                    stage,
                    received: 50,
                    total: Some(100),
                    ..DownloadJob::default()
                }],
                ..HostDownloads::default()
            };
            assert_eq!(downloads.arrow_share("github.com/a/b"), share, "{stage:?}");
            assert_eq!(downloads.arrow_share("github.com/a/c"), None);
        }
    }
}
