#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DownloadStage {
    #[default]
    Waiting,
    Downloading,
    Paused,
    Installing,
    Done,
    Failed,
}

impl DownloadStage {
    pub fn is_active(self) -> bool {
        !matches!(self, Self::Done | Self::Failed)
    }

    pub fn has_started(self) -> bool {
        self == Self::Installing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use DownloadStage::{Done, Downloading, Failed, Installing, Paused, Waiting};

    #[test]
    fn a_job_is_active_until_its_run_has_ended() {
        let stages = [Waiting, Downloading, Paused, Installing, Done, Failed];
        let active = stages.map(DownloadStage::is_active);
        assert_eq!(active, [true, true, true, true, false, false]);
    }
}
