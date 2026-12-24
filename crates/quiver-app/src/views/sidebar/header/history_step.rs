use gpui::Context;
use quiver_state::i18n::en::nav;
use quiver_state::i18n::Key;
use quiver_ui::IconName;

use crate::model::{AppModel, History};

#[derive(Clone, Copy)]
pub(super) enum HistoryStep {
    Back,
    Forward,
}

impl HistoryStep {
    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Back => "sidebar.back",
            Self::Forward => "sidebar.forward",
        }
    }

    pub(super) fn icon(self) -> IconName {
        match self {
            Self::Back => IconName::ArrowLeft,
            Self::Forward => IconName::ArrowRight,
        }
    }

    pub(super) fn label(self) -> Key {
        match self {
            Self::Back => nav::BACK,
            Self::Forward => nav::FORWARD,
        }
    }

    pub(super) fn is_open(
        self,
        history: &History,
    ) -> bool {
        match self {
            Self::Back => history.can_go_back(),
            Self::Forward => history.can_go_forward(),
        }
    }

    pub(super) fn take(
        self,
        app: &mut AppModel,
        cx: &mut Context<AppModel>,
    ) {
        match self {
            Self::Back => app.back(cx),
            Self::Forward => app.forward(cx),
        }
    }
}
