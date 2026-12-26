use gpui::{AnyElement, IntoElement, SharedString};

use crate::sidebar::hosts::slide_stage::SlideStage;
use crate::sidebar::hosts::slide_towards::SlideTowards;

pub struct LeavingPane {
    pub(crate) name: SharedString,
    pub(crate) pane: AnyElement,
    pub(crate) towards: SlideTowards,
    pub(crate) stage: SlideStage,
}

impl LeavingPane {
    pub fn new(
        name: impl Into<SharedString>,
        pane: impl IntoElement,
        towards: SlideTowards,
        stage: SlideStage,
    ) -> Self {
        Self {
            name: name.into(),
            pane: pane.into_any_element(),
            towards,
            stage,
        }
    }
}
