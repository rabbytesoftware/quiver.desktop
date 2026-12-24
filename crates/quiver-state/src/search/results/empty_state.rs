use crate::i18n::{en::search, Key};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum EmptyState {
    Unreachable,
    Idle,
    WithRefusal,
    EmptyEverywhere,
}

impl EmptyState {
    pub fn text(&self) -> Key {
        match self {
            Self::Unreachable => search::RESULTS_UNREACHABLE,
            Self::Idle => search::RESULTS_IDLE,
            Self::WithRefusal => search::RESULTS_EMPTY_WITH_REFUSAL,
            Self::EmptyEverywhere => search::RESULTS_EMPTY_EVERYWHERE,
        }
    }
}
