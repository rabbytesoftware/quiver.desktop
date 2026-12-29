use crate::domain::{DownloadJob, DownloadStage};
use crate::i18n::en::arrow_page::downloads;
use crate::i18n::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobButton {
    Pause,
    Resume,
    DownloadNow,
    Cancel,
}

impl JobButton {
    pub fn label(self) -> Key {
        match self {
            Self::Pause => downloads::PAUSE,
            Self::Resume => downloads::RESUME,
            Self::DownloadNow => downloads::NOW,
            Self::Cancel => downloads::CANCEL,
        }
    }

    pub fn failed(self) -> Key {
        match self {
            Self::Pause => downloads::NOT_PAUSED,
            Self::Resume => downloads::NOT_RESUMED,
            Self::DownloadNow => downloads::NOT_NOW,
            Self::Cancel => downloads::NOT_CANCELLED,
        }
    }
}

pub fn job_buttons(job: &DownloadJob) -> Vec<JobButton> {
    let first = match job.stage {
        DownloadStage::Waiting => JobButton::DownloadNow,
        DownloadStage::Downloading => JobButton::Pause,
        DownloadStage::Paused => JobButton::Resume,
        DownloadStage::Installing | DownloadStage::Done | DownloadStage::Failed => {
            return Vec::new();
        }
    };
    vec![first, JobButton::Cancel]
}

#[cfg(test)]
mod tests {
    use super::*;
    use DownloadStage::{Done, Downloading, Failed, Installing, Paused, Waiting};
    use JobButton::{Cancel, DownloadNow, Pause, Resume};

    #[test]
    fn what_a_card_offers_follows_from_where_its_download_is() {
        for (stage, expected) in [
            (Waiting, vec![DownloadNow, Cancel]),
            (Downloading, vec![Pause, Cancel]),
            (Paused, vec![Resume, Cancel]),
            (Installing, vec![]),
            (Done, vec![]),
            (Failed, vec![]),
        ] {
            let job = DownloadJob {
                stage,
                ..DownloadJob::default()
            };
            assert_eq!(job_buttons(&job), expected, "{stage:?}");
        }
    }
}
