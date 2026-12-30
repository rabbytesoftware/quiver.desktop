mod settings_group;
mod settings_tab;
mod tab_group;

use super::RemoteControl;
use crate::i18n::Translator;

pub use settings_group::SettingsGroup;
pub use settings_tab::SettingsTab;
pub use tab_group::TabGroup;

pub fn tab_groups(
    words: &str,
    host: &str,
    remote: RemoteControl,
    translator: &Translator,
) -> Vec<TabGroup> {
    let found = tabs_found(words, translator);
    SettingsGroup::ALL
        .into_iter()
        .map(|group| TabGroup {
            group,
            host: host_of(group, host, remote),
            tabs: found
                .iter()
                .copied()
                .filter(|tab| tab.group() == group)
                .collect(),
        })
        .filter(|group| !group.tabs.is_empty())
        .collect()
}

pub fn tab_shown(
    chosen: SettingsTab,
    words: &str,
    translator: &Translator,
) -> SettingsTab {
    let found = tabs_found(words, translator);
    if found.contains(&chosen) {
        return chosen;
    }
    found.first().copied().unwrap_or_default()
}

fn tabs_found(
    words: &str,
    translator: &Translator,
) -> Vec<SettingsTab> {
    SettingsTab::ALL
        .into_iter()
        .filter(|tab| tab.answers(words, translator))
        .collect()
}

fn host_of(
    group: SettingsGroup,
    host: &str,
    remote: RemoteControl,
) -> Option<String> {
    let names_host = group == SettingsGroup::Engine && remote.is_on();
    names_host.then(|| host.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Locale;
    use SettingsTab::{Appearance, Developer, Engine, General, Remote};

    const ENGLISH: Translator = Translator::new(Locale::En);

    fn group(
        group: SettingsGroup,
        tabs: &[SettingsTab],
    ) -> TabGroup {
        TabGroup {
            group,
            host: None,
            tabs: tabs.to_vec(),
        }
    }

    #[test]
    fn the_tabs_stand_in_three_groups() {
        assert_eq!(
            tab_groups("", "Home Lab", RemoteControl::Off, &ENGLISH),
            [
                group(SettingsGroup::Client, &[General, Appearance, Remote]),
                group(SettingsGroup::Engine, &[Engine]),
                group(SettingsGroup::Developer, &[Developer]),
            ]
        );
    }

    #[test]
    fn the_engine_group_names_its_host_with_remote_control_on() {
        assert_eq!(
            tab_groups("ports", "Home Lab", RemoteControl::On, &ENGLISH),
            [TabGroup {
                host: Some("Home Lab".into()),
                ..group(SettingsGroup::Engine, &[Engine])
            }]
        );
    }

    #[test]
    fn a_search_reads_the_names_and_what_is_inside() {
        for (words, expected) in [
            ("APPEAR", vec![Appearance]),
            (" texture ", vec![Appearance]),
            ("updates", vec![General, Engine]),
            ("arrows", vec![General]),
            ("pineapple", vec![]),
        ] {
            assert_eq!(tabs_found(words, &ENGLISH), expected, "{words}");
        }
    }

    #[test]
    fn the_page_follows_the_search_only_when_it_has_to() {
        for (chosen, words, expected) in [
            (Engine, "", Engine),
            (Engine, "updates", Engine),
            (Developer, "updates", General),
            (Developer, "pineapple", General),
        ] {
            assert_eq!(tab_shown(chosen, words, &ENGLISH), expected, "{words}");
        }
    }
}
