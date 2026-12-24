use gpui::{AnyElement, IntoElement};

use crate::sidebar::hosts::slide_stage::SlideStage;
use crate::sidebar::hosts::slide_towards::SlideTowards;

pub struct LeavingPane {
    pub(crate) pane: AnyElement,
    pub(crate) towards: SlideTowards,
    pub(crate) stage: SlideStage,
}

impl LeavingPane {
    pub fn new(
        pane: impl IntoElement,
        towards: SlideTowards,
        stage: SlideStage,
    ) -> Self {
        Self {
            pane: pane.into_any_element(),
            towards,
            stage,
        }
    }
}
