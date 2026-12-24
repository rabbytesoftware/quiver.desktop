use gpui::Context;

use crate::model::{AppModel, Route};

#[derive(Clone, PartialEq, Eq)]
pub enum AskedFrom {
    Page(Route),
    Modal(&'static str),
}

impl AskedFrom {
    pub fn page_of(model: &AppModel) -> Self {
        Self::Page(model.route().clone())
    }

    pub(super) fn is_shown_in(
        &self,
        model: &AppModel,
    ) -> bool {
        match self {
            Self::Page(route) => model.route() == route,
            Self::Modal(id) => model.modals.is_open(id),
        }
    }

    pub(super) fn open(
        &self,
        model: &mut AppModel,
        arrow: &str,
        cx: &mut Context<AppModel>,
    ) {
        if matches!(self, Self::Page(_)) {
            model.open_arrow(arrow, None, cx);
        }
    }
}
