use super::model::TileInput;
use super::Interface;
use crate::arrow_details::banner::Action;
use crate::domain::ArrowState;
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

    pub fn action(self) -> Option<Action> {
        match self {
            Self::Get | Self::Install => Some(Action::Install),
            Self::Update => Some(Action::Update),
            Self::Start => Some(Action::Start),
            Self::Stop => Some(Action::Stop),
            Self::Open => None,
        }
    }

    pub(super) fn of(input: &TileInput) -> Option<Self> {
        let offered = input.offered.as_ref()?;
        match input.page_of {
            Some(_) => Self::on_app_page(offered),
            None => Self::in_a_list(offered, input),
        }
    }

    fn on_app_page(offered: &Action) -> Option<Self> {
        match offered.clone().of_a_version()? {
            Action::Update => Some(Self::Update),
            _ => Some(Self::Install),
        }
    }

    fn in_a_list(
        offered: &Action,
        input: &TileInput,
    ) -> Option<Self> {
        let is_lost = input.state == Some(ArrowState::Detached);
        match offered {
            Action::Install => Some(Self::Get),
            Action::Start => Some(Self::Start),
            Action::Stop if is_lost => Some(Self::Stop),
            Action::Stop if input.interface == Interface::Window => Some(Self::Open),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::downloads::HostDownloads;
    use CardButton::{Get, Install, Open, Start, Stop, Update};

    fn card(state: ArrowState) -> TileInput {
        TileInput {
            user_installed: true,
            state: Some(state),
            can_start: true,
            ..TileInput::arrow("github.com/rabbyte/postgres", "PostgreSQL")
        }
    }

    fn in_both_places(input: TileInput) -> (Option<CardButton>, Option<CardButton>) {
        let input = input.with_downloads(&HostDownloads::default());
        let on_app_page = TileInput {
            page_of: Some("github.com/char2cs/crowbar".into()),
            ..input.clone()
        };
        (CardButton::of(&input), CardButton::of(&on_app_page))
    }

    #[test]
    fn a_card_has_the_one_thing_to_do_where_it_is() {
        for (state, in_a_list, on_app_page) in [
            (ArrowState::Absent, Some(Get), Some(Install)),
            (ArrowState::Ready, Some(Start), None),
            (ArrowState::Detached, Some(Stop), None),
            (ArrowState::Running, None, None),
            (ArrowState::Outdated, None, Some(Update)),
            (ArrowState::Installing, None, None),
            (ArrowState::Updating, None, None),
            (ArrowState::Removed, None, Some(Install)),
        ] {
            let buttons = in_both_places(card(state));
            assert_eq!(buttons, (in_a_list, on_app_page), "{state:?}");
        }
    }

    #[test]
    fn an_interface_that_answers_is_opened_unless_its_arrow_is_lost() {
        for (state, expected) in [
            (ArrowState::Running, Some(Open)),
            (ArrowState::Detached, Some(Stop)),
        ] {
            let with_window = TileInput {
                interface: Interface::Window,
                ..card(state)
            };
            assert_eq!(in_both_places(with_window), (expected, None), "{state:?}");
        }
    }

    #[test]
    fn quivers_own_arrows_never_start_or_stop_from_a_card() {
        for namespace in [
            "github.com/rabbytesoftware/quiver.desktop",
            "github.com/rabbytesoftware/quiver.core",
        ] {
            for (state, in_a_list, on_app_page) in [
                (ArrowState::Absent, Some(Get), Some(Install)),
                (ArrowState::Outdated, None, Some(Update)),
                (ArrowState::Ready, None, None),
                (ArrowState::Detached, None, None),
            ] {
                let own = TileInput {
                    namespace: namespace.into(),
                    ..card(state)
                };
                let buttons = in_both_places(own);
                assert_eq!(buttons, (in_a_list, on_app_page), "{namespace} {state:?}");
            }
        }
    }
}
