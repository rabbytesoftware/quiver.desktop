use crate::i18n::{en::settings as text, Key};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingsGroup {
    Client,
    Engine,
    Developer,
}

impl SettingsGroup {
    pub(super) const ALL: [Self; 3] = [Self::Client, Self::Engine, Self::Developer];

    pub fn label(self) -> Key {
        match self {
            Self::Client => text::GROUP_CLIENT,
            Self::Engine => text::GROUP_ENGINE,
            Self::Developer => text::GROUP_DEVELOPER,
        }
    }
}
