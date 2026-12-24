use crate::i18n::{en::settings, Key};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SettingsTab {
    #[default]
    General,
    Appearance,
    Engine,
    Developer,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TabItem {
    pub id: SettingsTab,
    pub label: Key,
}

pub fn visible_tabs() -> Vec<TabItem> {
    vec![
        TabItem {
            id: SettingsTab::General,
            label: settings::TAB_GENERAL,
        },
        TabItem {
            id: SettingsTab::Appearance,
            label: settings::TAB_APPEARANCE,
        },
        TabItem {
            id: SettingsTab::Engine,
            label: settings::TAB_ENGINE,
        },
        TabItem {
            id: SettingsTab::Developer,
            label: settings::TAB_DEVELOPER,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_build_lists_the_same_pages_in_the_same_order() {
        let pages: Vec<SettingsTab> = visible_tabs().iter().map(|tab| tab.id).collect();
        let wanted = [
            SettingsTab::General,
            SettingsTab::Appearance,
            SettingsTab::Engine,
            SettingsTab::Developer,
        ];
        assert_eq!(pages, wanted);
        assert_eq!(SettingsTab::default(), SettingsTab::General);
    }
}
