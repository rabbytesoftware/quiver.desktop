mod mode_labels;

use crate::i18n::{en::nav, Key};

pub use mode_labels::ModeLabels;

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

    pub fn path(self) -> &'static str {
        match self {
            Self::Discover => "/",
            Self::Library => "/library",
            Self::Downloads => "/downloads",
        }
    }

    pub fn lit_at(path: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.path() == path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_page_of_a_tab_lights_it() {
        for (path, expected) in [
            ("/", Some(Mode::Discover)),
            ("/library", Some(Mode::Library)),
            ("/downloads", Some(Mode::Downloads)),
            ("/recommended", None),
            ("/collections", None),
            ("/search", None),
            ("/settings", None),
            ("/arrow/github.com/a/b", None),
        ] {
            assert_eq!(Mode::lit_at(path), expected, "{path}");
        }
    }
}
