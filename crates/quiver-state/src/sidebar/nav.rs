use crate::i18n::{en::nav, Key};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Discover,
    Library,
    Downloads,
}

impl Mode {
    pub const ALL: [Self; 3] = [Self::Discover, Self::Library, Self::Downloads];

    pub fn label(self) -> Key {
        match self {
            Self::Discover => nav::DISCOVER,
            Self::Library => nav::LIBRARY,
            Self::Downloads => nav::DOWNLOADS,
        }
    }
}
