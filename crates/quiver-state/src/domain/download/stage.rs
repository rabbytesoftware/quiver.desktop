#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DownloadStage {
    #[default]
    Queued,
    Downloading,
    Installing,
    Done,
    Failed,
    Cancelled,
}

impl DownloadStage {
    pub fn parse(wire: &str) -> Option<Self> {
        match wire {
            "queued" => Some(Self::Queued),
            "downloading" => Some(Self::Downloading),
            "installing" => Some(Self::Installing),
            "done" => Some(Self::Done),
            "failed" => Some(Self::Failed),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }

    pub fn is_active(self) -> bool {
        matches!(self, Self::Queued | Self::Downloading | Self::Installing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_stage_of_the_contract_and_nothing_else() {
        let read = [
            "queued",
            "downloading",
            "installing",
            "done",
            "failed",
            "cancelled",
            "verifying",
        ]
        .map(DownloadStage::parse);
        assert_eq!(
            read,
            [
                Some(DownloadStage::Queued),
                Some(DownloadStage::Downloading),
                Some(DownloadStage::Installing),
                Some(DownloadStage::Done),
                Some(DownloadStage::Failed),
                Some(DownloadStage::Cancelled),
                None,
            ]
        );
    }

    #[test]
    fn a_job_is_active_until_it_ends() {
        use DownloadStage::*;
        let active = [Queued, Downloading, Installing, Done, Failed, Cancelled]
            .map(DownloadStage::is_active);
        assert_eq!(active, [true, true, true, false, false, false]);
    }
}
