mod card_pointer;
mod data_folder;
mod install_from;
mod library_slot;
mod manifest_line;
mod manifest_lines;
mod own_arrow;
mod quiver;
mod quiver_art;
mod unquoted;

use std::time::Duration;

use crate::domain::QUIVER_DESKTOP_NAMESPACE;
use crate::i18n::{en::home as text, Key, Translator};
use crate::namespace::name_in;
use crate::persistence::KeyValueStore;
use crate::tile::TileInput;

pub use card_pointer::CardPointer;
pub use data_folder::DataFolder;
pub use install_from::InstallFrom;
pub use library_slot::LibrarySlot;
pub use quiver_art::{quiver_art, QUIVER_BANNER, QUIVER_ICON};

pub const INSTALL_STEPS: [Key; 4] = [
    text::FIRST_LAUNCH_FETCH,
    text::FIRST_LAUNCH_VERIFY,
    text::FIRST_LAUNCH_UNPACK,
    text::FIRST_LAUNCH_REGISTER,
];

const SEEN_KEY: &str = "quiver.firstLaunchSeen";
const SEEN: &str = "true";
const BEGUN: &str = "false";
const STEP_TIME: Duration = Duration::from_millis(750);
const LAST_LOOK: Duration = Duration::from_millis(150);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirstLaunch {
    Waiting,
    Installing { steps_done: usize },
    Over,
}

impl FirstLaunch {
    pub fn load(
        store: &dyn KeyValueStore,
        folder: DataFolder,
    ) -> Self {
        match (store.get(SEEN_KEY), folder) {
            (Ok(Some(seen)), _) if seen != SEEN => Self::Waiting,
            (Ok(None), DataFolder::New) => Self::Waiting,
            (Ok(_), _) => Self::Over,
            (Err(error), _) => {
                log::warn!("whether Quiver was opened before cannot be read: {error}");
                Self::Over
            }
        }
    }

    pub fn save_begun(store: &dyn KeyValueStore) -> Result<(), String> {
        store.set(SEEN_KEY, BEGUN)
    }

    pub fn save_seen(store: &dyn KeyValueStore) -> Result<(), String> {
        store.set(SEEN_KEY, SEEN)
    }

    pub fn is_over(self) -> bool {
        self == Self::Over
    }

    pub fn after_install(
        self,
        from: InstallFrom,
    ) -> Self {
        match (self, from) {
            (Self::Waiting, InstallFrom::Page) => Self::Installing { steps_done: 0 },
            (Self::Waiting, InstallFrom::Card | InstallFrom::Menu | InstallFrom::Drop) => {
                Self::Over
            }
            (Self::Installing { .. } | Self::Over, _) => self,
        }
    }

    pub fn next_change_in(self) -> Option<Duration> {
        match self {
            Self::Installing { steps_done } if steps_done < INSTALL_STEPS.len() => Some(STEP_TIME),
            Self::Installing { .. } => Some(LAST_LOOK),
            Self::Waiting | Self::Over => None,
        }
    }

    pub fn after_change(self) -> Self {
        match self {
            Self::Installing { steps_done } if steps_done < INSTALL_STEPS.len() => {
                Self::Installing {
                    steps_done: steps_done + 1,
                }
            }
            Self::Installing { .. } => Self::Over,
            Self::Waiting | Self::Over => self,
        }
    }

    pub fn library_slot(
        self,
        pointer: CardPointer,
    ) -> LibrarySlot {
        if self != Self::Waiting {
            return LibrarySlot::Row;
        }
        match pointer {
            CardPointer::Away => LibrarySlot::Outline,
            CardPointer::OnCard | CardPointer::OnInstallButton | CardPointer::Dragging => {
                LibrarySlot::DarkOutline
            }
            CardPointer::DraggingOverSidebar => LibrarySlot::LandingRow,
        }
    }
}

pub fn second_line(translator: &Translator) -> String {
    let version = translator.t(text::FIRST_LAUNCH_VERSION);
    format!("{} · {version}", name_in(QUIVER_DESKTOP_NAMESPACE))
}

pub fn card(translator: &Translator) -> TileInput {
    TileInput {
        description: translator.t(text::FIRST_LAUNCH_ABOUT),
        banner: Some(QUIVER_BANNER.into()),
        icon: Some(QUIVER_ICON.into()),
        ..TileInput::arrow(
            QUIVER_DESKTOP_NAMESPACE,
            &translator.t(text::FIRST_LAUNCH_NAME),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Locale;
    use crate::persistence::InMemoryKeyValueStore;

    const INSTALLING: FirstLaunch = FirstLaunch::Installing { steps_done: 1 };

    #[test]
    fn it_shows_once() {
        let store = InMemoryKeyValueStore::new();
        let in_folder = |folder| FirstLaunch::load(&store, folder);
        assert_eq!(in_folder(DataFolder::New), FirstLaunch::Waiting);
        assert_eq!(in_folder(DataFolder::InUse), FirstLaunch::Over);
        FirstLaunch::save_begun(&store).unwrap();
        assert_eq!(in_folder(DataFolder::InUse), FirstLaunch::Waiting);
        FirstLaunch::save_seen(&store).unwrap();
        assert_eq!(in_folder(DataFolder::InUse), FirstLaunch::Over);
    }

    #[test]
    fn only_the_page_shows_the_install() {
        let begun = FirstLaunch::Installing { steps_done: 0 };
        for (before, from, expected) in [
            (FirstLaunch::Waiting, InstallFrom::Card, FirstLaunch::Over),
            (FirstLaunch::Waiting, InstallFrom::Menu, FirstLaunch::Over),
            (FirstLaunch::Waiting, InstallFrom::Drop, FirstLaunch::Over),
            (FirstLaunch::Waiting, InstallFrom::Page, begun),
            (INSTALLING, InstallFrom::Page, INSTALLING),
            (FirstLaunch::Over, InstallFrom::Page, FirstLaunch::Over),
        ] {
            assert_eq!(before.after_install(from), expected, "{before:?} {from:?}");
        }
    }

    #[test]
    fn the_install_runs_its_four_steps_and_ends() {
        let mut now = FirstLaunch::Waiting.after_install(InstallFrom::Page);
        let mut waits = Vec::new();
        while let Some(wait) = now.next_change_in() {
            waits.push(wait.as_millis());
            now = now.after_change();
        }
        assert_eq!(
            (waits, now),
            (vec![750, 750, 750, 750, 150], FirstLaunch::Over)
        );
    }

    #[test]
    fn nothing_moves_by_itself_outside_the_install() {
        for still in [FirstLaunch::Waiting, FirstLaunch::Over] {
            assert_eq!(
                (still.next_change_in(), still.after_change()),
                (None, still)
            );
        }
    }

    #[test]
    fn the_slot_answers_the_pointer_until_the_row_takes_it() {
        for (now, pointer, expected) in [
            (
                FirstLaunch::Waiting,
                CardPointer::Away,
                LibrarySlot::Outline,
            ),
            (
                FirstLaunch::Waiting,
                CardPointer::OnCard,
                LibrarySlot::DarkOutline,
            ),
            (
                FirstLaunch::Waiting,
                CardPointer::OnInstallButton,
                LibrarySlot::DarkOutline,
            ),
            (
                FirstLaunch::Waiting,
                CardPointer::Dragging,
                LibrarySlot::DarkOutline,
            ),
            (
                FirstLaunch::Waiting,
                CardPointer::DraggingOverSidebar,
                LibrarySlot::LandingRow,
            ),
            (INSTALLING, CardPointer::Away, LibrarySlot::Row),
        ] {
            assert_eq!(now.library_slot(pointer), expected, "{now:?} {pointer:?}");
        }
    }

    #[test]
    fn the_card_is_quivers_own_arrow() {
        assert_eq!(
            card(&Translator::new(Locale::En)),
            TileInput {
                description:
                    "A truly decentralized, cross-platform, open-source application store.".into(),
                banner: Some(QUIVER_BANNER.into()),
                icon: Some(QUIVER_ICON.into()),
                ..TileInput::arrow("github.com/rabbytesoftware/quiver.desktop", "Quiver")
            }
        );
    }
}
