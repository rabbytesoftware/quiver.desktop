use crate::i18n::{
    en::{design, home as text},
    Key,
};

const WIDE_CARDS: usize = 3;
const SMALL_CARDS: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HomeSection {
    Continue,
    Popular,
    Skeleton,
    Library,
    Collections,
}

impl HomeSection {
    pub fn title(self) -> Key {
        match self {
            Self::Continue => text::CONTINUE,
            Self::Popular | Self::Skeleton => design::POPULAR_TITLE,
            Self::Library => text::YOUR_LIBRARY,
            Self::Collections => text::COLLECTIONS,
        }
    }

    pub fn columns(self) -> usize {
        match self {
            Self::Continue | Self::Popular | Self::Skeleton => WIDE_CARDS,
            Self::Library | Self::Collections => SMALL_CARDS,
        }
    }
}
