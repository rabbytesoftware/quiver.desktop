use gpui::{App, Entity, WeakEntity};
use quiver_ui::OpenQuestion;

use super::{close, RemovalDialog};
use crate::model::AppModel;

#[derive(Clone)]
pub enum AskedRemoval {
    Alert(OpenQuestion),
    Dialog(WeakEntity<RemovalDialog>),
}

impl AskedRemoval {
    pub fn is_open(&self) -> bool {
        match self {
            Self::Alert(question) => question.is_open(),
            Self::Dialog(dialog) => dialog.upgrade().is_some(),
        }
    }

    pub fn withdraw(
        &self,
        app: &Entity<AppModel>,
        cx: &mut App,
    ) {
        match self {
            Self::Alert(question) => question.withdraw(cx),
            Self::Dialog(dialog) if dialog.upgrade().is_some() => close(app, cx),
            Self::Dialog(_) => {}
        }
    }
}
