use quiver_state::sidebar::HostSlide;
use quiver_ui::{SlideStage, SlideTowards};

use crate::views::sidebar::library::Library;

pub(in crate::views::sidebar) struct Crossing {
    pub to: String,
    pub towards: SlideTowards,
    pub stage: SlideStage,
    pub left: Option<Library>,
    pub is_over: bool,
}

pub(super) fn towards(
    from: usize,
    to: usize,
) -> SlideTowards {
    match to > from {
        true => SlideTowards::Next,
        false => SlideTowards::Previous,
    }
}

impl Crossing {
    pub(super) fn held(
        slide: HostSlide,
        to: String,
    ) -> Self {
        Self {
            to,
            towards: towards(slide.from, slide.to),
            stage: SlideStage::Held(slide.progress as f32),
            left: None,
            is_over: false,
        }
    }

    pub(super) fn going(
        to: String,
        towards: SlideTowards,
    ) -> Self {
        Self {
            to,
            towards,
            stage: SlideStage::Going,
            left: None,
            is_over: false,
        }
    }

    pub(super) fn is_held(&self) -> bool {
        matches!(self.stage, SlideStage::Held(_))
    }

    pub(super) fn is_running(&self) -> bool {
        !self.is_held() && !self.is_over
    }

    pub(in crate::views::sidebar) fn is_waiting(&self) -> bool {
        self.stage == SlideStage::Going && self.left.is_none()
    }
}
