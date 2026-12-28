use crate::arrow_details::StatusGlyph;
use crate::domain::{DownloadJob, DownloadStage, DownloadVerb};
use crate::i18n::en::arrow_page::downloads;
use crate::i18n::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardStage {
    Waiting,
    Downloading,
    Paused,
    Installing,
}

impl CardStage {
    pub fn of(
        job: &DownloadJob,
        paused: bool,
    ) -> Self {
        match (job.stage, paused) {
            (DownloadStage::Installing, _) => Self::Installing,
            (_, true) => Self::Paused,
            (DownloadStage::Downloading, false) => Self::Downloading,
            (_, false) => Self::Waiting,
        }
    }

    pub fn has_started(self) -> bool {
        self == Self::Installing
    }

    pub fn glyph(self) -> StatusGlyph {
        match self {
            Self::Downloading => StatusGlyph::Downloading,
            Self::Waiting | Self::Paused => StatusGlyph::DownloadAtRest,
            Self::Installing => StatusGlyph::Busy,
        }
    }

    pub fn label(
        self,
        verb: DownloadVerb,
    ) -> Key {
        match (self, verb) {
            (Self::Waiting, _) => downloads::STAGE_WAITING,
            (Self::Downloading, _) => downloads::STAGE_DOWNLOADING,
            (Self::Paused, _) => downloads::STAGE_PAUSED,
            (Self::Installing, DownloadVerb::Install) => downloads::STAGE_INSTALLING,
            (Self::Installing, DownloadVerb::Update) => downloads::STAGE_UPDATING,
            (Self::Installing, DownloadVerb::Switch) => downloads::STAGE_SWITCHING,
        }
    }
}

pub fn verb_label(verb: DownloadVerb) -> Key {
    match verb {
        DownloadVerb::Install => downloads::VERB_INSTALL,
        DownloadVerb::Update => downloads::VERB_UPDATE,
        DownloadVerb::Switch => downloads::VERB_SWITCH,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_says_where_its_job_is() {
        let of = |stage, paused| {
            let job = DownloadJob {
                stage,
                ..DownloadJob::default()
            };
            CardStage::of(&job, paused)
        };
        assert_eq!(of(DownloadStage::Queued, false), CardStage::Waiting);
        assert_eq!(of(DownloadStage::Queued, true), CardStage::Paused);
        assert_eq!(
            of(DownloadStage::Downloading, false),
            CardStage::Downloading
        );
        assert_eq!(of(DownloadStage::Downloading, true), CardStage::Paused);
        assert_eq!(of(DownloadStage::Installing, false), CardStage::Installing);
    }
}
