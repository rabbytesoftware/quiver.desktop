use super::SettingsGroup;
use crate::i18n::en::settings as text;
use crate::i18n::{Key, Translator};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SettingsTab {
    #[default]
    General,
    Appearance,
    Remote,
    Engine,
    Developer,
}

impl SettingsTab {
    pub const ALL: [Self; 5] = [
        Self::General,
        Self::Appearance,
        Self::Remote,
        Self::Engine,
        Self::Developer,
    ];

    pub fn label(self) -> Key {
        match self {
            Self::General => text::TAB_GENERAL,
            Self::Appearance => text::TAB_APPEARANCE,
            Self::Remote => text::TAB_REMOTE,
            Self::Engine => text::TAB_ENGINE,
            Self::Developer => text::TAB_DEVELOPER,
        }
    }

    pub fn reads_config(self) -> bool {
        matches!(self, Self::Engine | Self::Developer)
    }

    pub fn group(self) -> SettingsGroup {
        match self {
            Self::General | Self::Appearance | Self::Remote => SettingsGroup::Client,
            Self::Engine => SettingsGroup::Engine,
            Self::Developer => SettingsGroup::Developer,
        }
    }

    pub(super) fn answers(
        self,
        words: &str,
        translator: &Translator,
    ) -> bool {
        let about = format!(
            "{} {}",
            translator.t(self.label()),
            translator.t(self.contents())
        );
        about.to_lowercase().contains(&words.trim().to_lowercase())
    }

    fn contents(self) -> Key {
        match self {
            Self::General => text::TAB_GENERAL_CONTENTS,
            Self::Appearance => text::TAB_APPEARANCE_CONTENTS,
            Self::Remote => text::TAB_REMOTE_CONTENTS,
            Self::Engine => text::TAB_ENGINE_CONTENTS,
            Self::Developer => text::TAB_DEVELOPER_CONTENTS,
        }
    }
}
