use crate::domain::DownloadJob;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JobFailure {
    pub job_id: String,
    pub message: String,
}

impl JobFailure {
    pub fn of(job: &DownloadJob) -> Self {
        Self {
            job_id: job.id.clone(),
            message: job
                .failure
                .as_ref()
                .map(|failure| failure.message.clone())
                .unwrap_or_default(),
        }
    }
}
