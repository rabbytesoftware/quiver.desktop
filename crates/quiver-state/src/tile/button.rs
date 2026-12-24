use super::model::{TileInput, TileKind};
use super::Interface;
use crate::arrow_details::RunState;
use crate::domain::is_quiver_own_component;
use crate::i18n::{
    en::{arrow, design},
    Key,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardButton {
    Get,
    Start,
    Stop,
    Open,
    Install,
    Update,
}

impl CardButton {
    pub fn label(self) -> Key {
        match self {
            Self::Get => design::TILE_GET,
            Self::Start => arrow::ACTION_START,
            Self::Stop => arrow::ACTION_STOP,
            Self::Open => arrow::ACTION_OPEN,
            Self::Install => arrow::ACTION_INSTALL,
            Self::Update => arrow::ACTION_UPDATE,
        }
    }

    pub(super) fn of(input: &TileInput) -> Option<Self> {
        if input.kind == TileKind::Collection {
            return None;
        }
        let state = match input.state {
            Some(state) if input.user_installed => state,
            _ => RunState::Absent,
        };
        if state == RunState::Outdated || (state == RunState::Ready && input.update_ahead) {
            return Some(Self::Update);
        }
        match input.page_of {
            Some(_) => Self::on_app_page(state),
            None => Self::in_a_list(input, state),
        }
    }

    fn on_app_page(state: RunState) -> Option<Self> {
        let can_install = !state.is_installed() && !state.is_busy();
        can_install.then_some(Self::Install)
    }

    fn in_a_list(
        input: &TileInput,
        state: RunState,
    ) -> Option<Self> {
        let can_run = !is_quiver_own_component(&input.namespace);
        match state {
            RunState::Absent => Some(Self::Get),
            RunState::Ready if can_run => input.start_label.map(|_| Self::Start),
            RunState::Detached if can_run => Some(Self::Stop),
            RunState::Running if input.interface == Interface::Window => Some(Self::Open),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(state: RunState) -> TileInput {
        TileInput {
            user_installed: true,
            state: Some(state),
            start_label: Some(arrow::ACTION_START),
            ..TileInput::arrow("github.com/rabbyte/postgres", "PostgreSQL")
        }
    }

    #[test]
    fn a_card_in_a_list_has_the_one_thing_to_do_now() {
        for (state, expected) in [
            (RunState::Absent, Some(CardButton::Get)),
            (RunState::Ready, Some(CardButton::Start)),
            (RunState::Detached, Some(CardButton::Stop)),
            (RunState::Running, None),
            (RunState::Outdated, Some(CardButton::Update)),
            (RunState::Installing, None),
            (RunState::Removed, None),
        ] {
            assert_eq!(CardButton::of(&card(state)), expected, "{state:?}");
        }
    }

    #[test]
    fn what_there_is_to_run_to_open_and_to_update_changes_the_button() {
        let nothing_to_run = TileInput {
            start_label: None,
            ..card(RunState::Ready)
        };
        let with_window = TileInput {
            interface: Interface::Window,
            ..card(RunState::Running)
        };
        let found = TileInput {
            user_installed: false,
            ..card(RunState::Ready)
        };
        let collection = TileInput {
            kind: TileKind::Collection,
            ..card(RunState::Ready)
        };
        let own = TileInput {
            namespace: "github.com/rabbytesoftware/quiver.desktop".into(),
            ..card(RunState::Ready)
        };
        let own_behind = TileInput {
            state: Some(RunState::Outdated),
            ..own.clone()
        };
        let something_ahead = TileInput {
            update_ahead: true,
            ..card(RunState::Ready)
        };
        let on_an_apps_page = TileInput {
            page_of: Some("github.com/char2cs/crowbar".into()),
            ..something_ahead.clone()
        };
        for (input, expected) in [
            (own_behind, Some(CardButton::Update)),
            (something_ahead, Some(CardButton::Update)),
            (on_an_apps_page, Some(CardButton::Update)),
            (nothing_to_run, None),
            (with_window, Some(CardButton::Open)),
            (found, Some(CardButton::Get)),
            (collection, None),
            (own, None),
        ] {
            assert_eq!(CardButton::of(&input), expected, "{input:?}");
        }
    }

    #[test]
    fn a_card_on_an_apps_page_is_installed_or_updated() {
        for (state, expected) in [
            (RunState::Absent, Some(CardButton::Install)),
            (RunState::Removed, Some(CardButton::Install)),
            (RunState::Installing, None),
            (RunState::Outdated, Some(CardButton::Update)),
            (RunState::Ready, None),
            (RunState::Updating, None),
        ] {
            let input = TileInput {
                page_of: Some("github.com/char2cs/crowbar".into()),
                ..card(state)
            };
            assert_eq!(CardButton::of(&input), expected, "{state:?}");
        }
    }
}
