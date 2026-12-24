use crate::domain::{DownloadJob, DownloadProgress, DownloadStage};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DownloadFacts {
    pub received: u64,
    pub total: Option<u64>,
    pub rate: Option<u64>,
    pub eta_seconds: Option<u64>,
}

impl DownloadFacts {
    pub fn of(
        job: &DownloadJob,
        progress: Option<&DownloadProgress>,
        paused: bool,
    ) -> Self {
        let resting = Self {
            received: job.received,
            total: job.total,
            ..Self::default()
        };
        let is_downloading = job.stage == DownloadStage::Downloading && !paused;
        let Some(progress) = progress.filter(|p| is_downloading && p.job_id == job.id) else {
            return resting;
        };
        Self {
            received: progress.received,
            total: progress.total,
            rate: Some(progress.rate),
            eta_seconds: progress.eta_seconds,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(stage: DownloadStage) -> DownloadJob {
        DownloadJob {
            id: "1".into(),
            stage,
            received: 10,
            total: Some(100),
            ..DownloadJob::default()
        }
    }

    fn progress(job_id: &str) -> DownloadProgress {
        DownloadProgress {
            job_id: job_id.into(),
            received: 20,
            total: Some(100),
            rate: 5,
            eta_seconds: Some(16),
        }
    }

    #[test]
    fn speed_and_time_come_only_from_the_progress_of_the_job_that_downloads() {
        let resting = DownloadFacts {
            received: 10,
            total: Some(100),
            ..DownloadFacts::default()
        };
        let downloading = job(DownloadStage::Downloading);
        assert_eq!(
            DownloadFacts::of(&downloading, Some(&progress("1")), false),
            DownloadFacts {
                received: 20,
                total: Some(100),
                rate: Some(5),
                eta_seconds: Some(16),
            }
        );
        for (job, progress, paused) in [
            (&downloading, Some(progress("1")), true),
            (&downloading, Some(progress("2")), false),
            (&downloading, None, false),
            (&job(DownloadStage::Queued), Some(progress("1")), false),
        ] {
            assert_eq!(DownloadFacts::of(job, progress.as_ref(), paused), resting);
        }
    }
}
