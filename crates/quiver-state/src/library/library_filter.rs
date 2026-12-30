use crate::domain::{ArrowEntry, ArrowState};
use crate::i18n::{en::design, Key};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LibraryFilter {
    #[default]
    All,
    Running,
    Updates,
}

impl LibraryFilter {
    pub const ALL: [Self; 3] = [Self::All, Self::Running, Self::Updates];

    pub fn label(self) -> Key {
        match self {
            Self::All => design::LIBRARY_FILTER_ALL,
            Self::Running => design::LIBRARY_FILTER_RUNNING,
            Self::Updates => design::LIBRARY_FILTER_UPDATES,
        }
    }

    pub(super) fn keeps(
        self,
        arrow: &ArrowEntry,
    ) -> bool {
        match self {
            Self::All => true,
            Self::Running => arrow.state == ArrowState::Running,
            Self::Updates => arrow.state == ArrowState::Outdated,
        }
    }
}
