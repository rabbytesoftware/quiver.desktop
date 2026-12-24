use super::model::{TileInput, TileKind};
use super::Interface;
use crate::arrow_details::banner::Action;
use crate::arrow_details::{ArrowActionKind, RunState};
use crate::domain::is_quiver_own_component;
use crate::downloads::CardJob;
use crate::extensions::button_of;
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

    pub fn action(self) -> Option<ArrowActionKind> {
        match self {
            Self::Get | Self::Install => Some(ArrowActionKind::Install),
            Self::Update => Some(ArrowActionKind::Update),
            Self::Start => Some(ArrowActionKind::Execute),
            Self::Stop => Some(ArrowActionKind::Stop),
            Self::Open => None,
        }
    }

    pub(super) fn of(input: &TileInput) -> Option<Self> {
        if input.kind == TileKind::Collection || input.runs_a_method {
            return None;
        }
        let state = match input.state {
            Some(state) if input.user_installed => state,
            _ => RunState::Absent,
        };
        let button = match input.page_of {
            Some(_) => Self::on_app_page(input, state),
            None => Self::in_a_list(input, state),
        };
        button.filter(|button| button.is_left_by(input.job))
    }

    fn is_left_by(
        self,
        job: Option<CardJob>,
    ) -> bool {
        let (Some(job), Some(kind)) = (job, self.action()) else {
            return true;
        };
        job.allows(kind)
    }

    fn on_app_page(
        input: &TileInput,
        state: RunState,
    ) -> Option<Self> {
        match (button_of(state), state) {
            (Some(Action::Install), _) => Some(Self::Install),
            (Some(Action::Update), _) => Some(Self::Update),
            (None, RunState::Ready) if input.update_ahead => Some(Self::Update),
            _ => None,
        }
    }

    fn in_a_list(
        input: &TileInput,
        state: RunState,
    ) -> Option<Self> {
        let can_run = !is_quiver_own_component(&input.namespace);
        match state {
            RunState::Absent => Some(Self::Get),
            RunState::Ready if input.update_ahead => None,
            RunState::Ready if can_run && input.can_start => Some(Self::Start),
            RunState::Detached if can_run => Some(Self::Stop),
            RunState::Running if input.interface == Interface::Window => Some(Self::Open),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::DownloadVerb;
    use crate::downloads::CardStage;

    fn card(state: RunState) -> TileInput {
        TileInput {
            user_installed: true,
            state: Some(state),
            can_start: true,
            ..TileInput::arrow("github.com/rabbyte/postgres", "PostgreSQL")
        }
    }

    fn in_both_places(input: &TileInput) -> (Option<CardButton>, Option<CardButton>) {
        let on_app_page = TileInput {
            page_of: Some("github.com/char2cs/crowbar".into()),
            ..input.clone()
        };
        (CardButton::of(input), CardButton::of(&on_app_page))
    }

    #[test]
    fn a_card_in_a_list_has_the_one_thing_to_do_now() {
        for (state, expected) in [
            (RunState::Absent, Some(CardButton::Get)),
            (RunState::Ready, Some(CardButton::Start)),
            (RunState::Detached, Some(CardButton::Stop)),
            (RunState::Running, None),
            (RunState::Outdated, None),
            (RunState::Installing, None),
            (RunState::Removed, None),
        ] {
            assert_eq!(CardButton::of(&card(state)), expected, "{state:?}");
        }
    }

    #[test]
    fn what_there_is_to_run_and_to_open_changes_the_button() {
        let nothing_to_run = TileInput {
            can_start: false,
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
        let working = TileInput {
            runs_a_method: true,
            ..card(RunState::Ready)
        };
        let collection = TileInput {
            kind: TileKind::Collection,
            ..card(RunState::Ready)
        };
        for (input, expected) in [
            (nothing_to_run, None),
            (with_window, Some(CardButton::Open)),
            (found, Some(CardButton::Get)),
            (working, None),
            (collection, None),
        ] {
            assert_eq!(CardButton::of(&input), expected, "{input:?}");
        }
    }

    #[test]
    fn only_a_card_on_an_apps_page_offers_install_and_update() {
        let ahead = TileInput {
            update_ahead: true,
            ..card(RunState::Ready)
        };
        for (input, in_a_list, on_app_page) in [
            (
                card(RunState::Absent),
                Some(CardButton::Get),
                Some(CardButton::Install),
            ),
            (card(RunState::Removed), None, Some(CardButton::Install)),
            (card(RunState::Installing), None, None),
            (card(RunState::Outdated), None, Some(CardButton::Update)),
            (ahead, None, Some(CardButton::Update)),
            (card(RunState::Ready), Some(CardButton::Start), None),
            (card(RunState::Updating), None, None),
        ] {
            assert_eq!(
                in_both_places(&input),
                (in_a_list, on_app_page),
                "{input:?}"
            );
        }
    }

    #[test]
    fn a_card_never_offers_what_a_job_of_its_arrow_already_does() {
        use DownloadVerb::{Install, Switch, Update};
        let (get, start) = (Some(CardButton::Get), Some(CardButton::Start));
        for (state, stage, verb, alone, beside_the_job) in [
            (
                RunState::Absent,
                CardStage::Waiting,
                Install,
                (get, Some(CardButton::Install)),
                (None, None),
            ),
            (
                RunState::Outdated,
                CardStage::Downloading,
                Update,
                (None, Some(CardButton::Update)),
                (None, None),
            ),
            (
                RunState::Ready,
                CardStage::Waiting,
                Update,
                (start, None),
                (start, None),
            ),
            (
                RunState::Ready,
                CardStage::Waiting,
                Switch,
                (start, None),
                (None, None),
            ),
            (
                RunState::Ready,
                CardStage::Installing,
                Update,
                (start, None),
                (None, None),
            ),
            (
                RunState::Detached,
                CardStage::Paused,
                Switch,
                (Some(CardButton::Stop), None),
                (Some(CardButton::Stop), None),
            ),
        ] {
            let with_job = TileInput {
                job: Some(CardJob { stage, verb }),
                ..card(state)
            };
            assert_eq!(in_both_places(&card(state)), alone, "{state:?}");
            assert_eq!(in_both_places(&with_job), beside_the_job, "{with_job:?}");
        }
    }

    #[test]
    fn quivers_own_arrows_never_start_or_stop_from_a_card() {
        for namespace in [
            "github.com/rabbytesoftware/quiver.desktop",
            "github.com/rabbytesoftware/quiver.core",
        ] {
            let own = |state| TileInput {
                namespace: namespace.into(),
                ..card(state)
            };
            let ahead = TileInput {
                update_ahead: true,
                ..own(RunState::Ready)
            };
            for (input, in_a_list, on_app_page) in [
                (
                    own(RunState::Absent),
                    Some(CardButton::Get),
                    Some(CardButton::Install),
                ),
                (own(RunState::Outdated), None, Some(CardButton::Update)),
                (ahead, None, Some(CardButton::Update)),
                (own(RunState::Ready), None, None),
                (own(RunState::Detached), None, None),
            ] {
                assert_eq!(
                    in_both_places(&input),
                    (in_a_list, on_app_page),
                    "{input:?}"
                );
            }
        }
    }
}
