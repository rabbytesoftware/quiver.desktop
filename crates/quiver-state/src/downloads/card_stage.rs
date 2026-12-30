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
    pub fn of(job: &DownloadJob) -> Self {
        match job.stage {
            DownloadStage::Waiting => Self::Waiting,
            DownloadStage::Downloading => Self::Downloading,
            DownloadStage::Paused => Self::Paused,
            DownloadStage::Installing | DownloadStage::Done | DownloadStage::Failed => {
                Self::Installing
            }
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
