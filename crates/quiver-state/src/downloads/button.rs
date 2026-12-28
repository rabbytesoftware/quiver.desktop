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

pub fn job_buttons(
    job: &DownloadJob,
    paused: bool,
) -> Vec<JobButton> {
    let waits = matches!(
        job.stage,
        DownloadStage::Queued | DownloadStage::Downloading
    );
    if !waits {
        return Vec::new();
    }
    let first = match (job.is_front(), paused) {
        (true, true) => JobButton::Resume,
        (true, false) => JobButton::Pause,
        (false, _) => JobButton::DownloadNow,
    };
    vec![first, JobButton::Cancel]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buttons(
        stage: DownloadStage,
        position: Option<u32>,
        paused: bool,
    ) -> Vec<JobButton> {
        let job = DownloadJob {
            stage,
            position,
            ..DownloadJob::default()
        };
        job_buttons(&job, paused)
    }

    #[test]
    fn the_front_pauses_or_resumes_and_the_others_can_go_first() {
        use DownloadStage::{Downloading, Queued};
        use JobButton::{Cancel, DownloadNow, Pause, Resume};
        assert_eq!(buttons(Downloading, Some(0), false), [Pause, Cancel]);
        assert_eq!(buttons(Queued, Some(0), true), [Resume, Cancel]);
        assert_eq!(buttons(Queued, Some(1), true), [DownloadNow, Cancel]);
        assert_eq!(buttons(Queued, Some(2), false), [DownloadNow, Cancel]);
    }

    #[test]
    fn nothing_is_left_to_press_once_the_steps_started() {
        use DownloadStage::{Cancelled, Done, Failed, Installing};
        for stage in [Installing, Done, Failed, Cancelled] {
            assert_eq!(buttons(stage, None, false), []);
        }
    }
}
