use crate::i18n::en::arrow_page::settings;
use crate::i18n::Key;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SecretState {
    #[default]
    Empty,
    Typed,
    Saved,
    ForNextRun,
    NotSaved,
}

impl SecretState {
    pub fn label(self) -> Option<Key> {
        match self {
            Self::Empty | Self::Typed => None,
            Self::Saved => Some(settings::SAVED),
            Self::ForNextRun | Self::NotSaved => Some(settings::NOT_SAVED),
        }
    }
}
