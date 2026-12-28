use gpui::Context;

use crate::model::{AppModel, Route};

#[derive(Clone, PartialEq, Eq)]
pub enum AskedFrom {
    Page(Route),
    DialogOfTheArrow { page: Route, dialog: &'static str },
    Elsewhere,
}

impl AskedFrom {
    pub fn page_of(model: &AppModel) -> Self {
        Self::Page(model.route().clone())
    }

    pub fn dialog_of_the_arrow(
        model: &AppModel,
        dialog: &'static str,
    ) -> Self {
        Self::DialogOfTheArrow {
            page: model.route().clone(),
            dialog,
        }
    }

    pub(super) fn close_its_dialog(
        &self,
        model: &mut AppModel,
        cx: &mut Context<AppModel>,
    ) {
        if let Self::DialogOfTheArrow { dialog, .. } = self {
            model.close_modal(dialog, cx);
        }
    }

    pub(super) fn is_page_in(
        &self,
        model: &AppModel,
    ) -> bool {
        match self {
            Self::Page(page) | Self::DialogOfTheArrow { page, .. } => model.route() == page,
            Self::Elsewhere => false,
        }
    }
}
