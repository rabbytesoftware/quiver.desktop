use crate::domain::DownloadJob;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DownloadFacts {
    pub received: u64,
    pub total: Option<u64>,
    pub rate: Option<u64>,
    pub seconds_left: Option<u64>,
}

impl DownloadFacts {
    pub fn of(job: &DownloadJob) -> Self {
        Self {
            received: job.received,
            total: job.total,
            rate: job.rate,
            seconds_left: job.seconds_left,
        }
    }
}
