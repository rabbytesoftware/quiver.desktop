use super::model::TileInput;
use super::Interface;
use crate::arrow_details::banner::Action;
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

    pub(super) fn installs(self) -> bool {
        self.action().is_some_and(|action| action.installs())
    }

    pub(super) fn of(input: &TileInput) -> Option<Self> {
        input
            .offered
            .iter()
            .find_map(|offered| match input.page_of {
                Some(_) => Self::on_app_page(offered),
                None => Self::in_a_list(offered, input.interface),
            })
    }

    fn on_app_page(offered: &Action) -> Option<Self> {
        match offered.clone().of_a_version()? {
            Action::Update => Some(Self::Update),
            _ => Some(Self::Install),
        }
    }

    fn in_a_list(
        offered: &Action,
        interface: Interface,
    ) -> Option<Self> {
        match offered {
            Action::Install | Action::Reinstall => Some(Self::Get),
            Action::Start => Some(Self::Start),
            Action::Stop if interface == Interface::Window => Some(Self::Open),
            Action::Stop => Some(Self::Stop),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::example_game::{game, PLATFORM};
    use crate::arrow_details::banner::Offer;
    use crate::domain::{ArrowDetail, ArrowState};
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
        let input = input.with_downloads(&HostDownloads::default(), str::to_owned);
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
            (ArrowState::Running, Some(Stop), None),
            (ArrowState::Outdated, Some(Start), Some(Update)),
            (ArrowState::Installing, None, None),
            (ArrowState::Updating, None, None),
            (ArrowState::Removed, Some(Get), Some(Install)),
        ] {
            let buttons = in_both_places(card(state));
            assert_eq!(buttons, (in_a_list, on_app_page), "{state:?}");
        }
    }

    #[test]
    fn a_card_has_a_button_where_the_page_has_one() {
        let startable = [
            (ArrowState::Absent, Some(Action::Install), Some(Get)),
            (ArrowState::Installing, None, None),
            (ArrowState::Updating, None, None),
            (ArrowState::Ready, Some(Action::Start), Some(Start)),
            (ArrowState::Running, Some(Action::Stop), Some(Stop)),
            (ArrowState::Stopping, None, None),
            (ArrowState::Draining, None, None),
            (ArrowState::Detached, Some(Action::Stop), Some(Stop)),
            (ArrowState::Uninstalling, None, None),
            (ArrowState::Removed, Some(Action::Reinstall), Some(Get)),
            (ArrowState::Outdated, Some(Action::Update), Some(Start)),
        ];
        let without_execute = [
            (ArrowState::Absent, Some(Action::Install), Some(Get)),
            (ArrowState::Ready, None, None),
            (ArrowState::Removed, Some(Action::Reinstall), Some(Get)),
            (ArrowState::Outdated, Some(Action::Update), None),
        ];
        let cases = startable.into_iter().map(|case| (true, case));
        let others = without_execute.into_iter().map(|case| (false, case));
        for (can_start, (state, on_page, on_card)) in cases.chain(others) {
            let page = ArrowDetail {
                startable: Some(can_start),
                ..game(state)
            };
            let input = TileInput {
                can_start,
                ..card(state)
            };
            let main = Offer::of(&page, &HostDownloads::default(), PLATFORM).main;
            let shown = (main, in_both_places(input).0);
            assert_eq!(shown, (on_page, on_card), "{state:?} {can_start}");
        }
    }

    #[test]
    fn an_interface_that_answers_is_opened() {
        let with_window = TileInput {
            interface: Interface::Window,
            ..card(ArrowState::Running)
        };
        assert_eq!(in_both_places(with_window), (Some(Open), None));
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
