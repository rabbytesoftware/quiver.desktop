use super::{share_of, CardStage, DownloadFacts, HostDownloads};

impl HostDownloads {
    pub fn arrow_share(
        &self,
        namespace: &str,
    ) -> Option<f32> {
        let job = self.active_job(namespace)?;
        let paused = self.is_paused(job);
        let facts = DownloadFacts::of(job, self.progress.as_ref(), paused);
        match CardStage::of(job, paused) {
            CardStage::Downloading | CardStage::Paused => share_of(facts.received, facts.total),
            CardStage::Waiting | CardStage::Installing => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{DownloadJob, DownloadProgress, DownloadQueue, DownloadStage};

    #[test]
    fn the_newest_progress_counts_until_the_steps_begin() {
        for (stage, share) in [
            (DownloadStage::Queued, None),
            (DownloadStage::Downloading, Some(0.5)),
            (DownloadStage::Installing, None),
        ] {
            let job = DownloadJob {
                id: "1".into(),
                namespace: "github.com/a/b@v2".into(),
                stage,
                position: Some(0),
                total: Some(200),
                ..DownloadJob::default()
            };
            let downloads = HostDownloads {
                queue: DownloadQueue {
                    paused: false,
                    jobs: vec![job],
                },
                progress: Some(DownloadProgress {
                    job_id: "1".into(),
                    received: 100,
                    total: Some(200),
                    ..DownloadProgress::default()
                }),
                ..HostDownloads::default()
            };
            assert_eq!(downloads.arrow_share("github.com/a/b"), share, "{stage:?}");
            assert_eq!(downloads.arrow_share("github.com/a/c"), None);
        }
    }
}
