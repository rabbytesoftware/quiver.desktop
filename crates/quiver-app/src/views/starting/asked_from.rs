use gpui::Context;

use crate::model::{AppModel, Route};

#[derive(Clone, PartialEq, Eq)]
pub enum AskedFrom {
    Page(Route),
    PageOfTheArrow(Route),
    Modal(&'static str),
}

impl AskedFrom {
    pub fn page_of(model: &AppModel) -> Self {
        Self::Page(model.route().clone())
    }

    pub fn page_of_the_arrow(model: &AppModel) -> Self {
        Self::PageOfTheArrow(model.route().clone())
    }

    pub(super) fn is_page_in(
        &self,
        model: &AppModel,
    ) -> bool {
        match self {
            Self::Page(route) | Self::PageOfTheArrow(route) => model.route() == route,
            Self::Modal(_) => false,
        }
    }

    pub(super) fn is_shown_in(
        &self,
        model: &AppModel,
    ) -> bool {
        match self {
            Self::Modal(id) => model.modals.is_open(id),
            page => page.is_page_in(model),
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
