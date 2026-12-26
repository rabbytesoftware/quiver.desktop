use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, relative, AnyElement, App, Div, ElementId, Window};

use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::glide::followed;
use crate::motion::pace::Pace;
use crate::motion::wanted_motion::WantedMotion;
use crate::sidebar::hosts::leaving_pane::LeavingPane;
use crate::style::ids::child_id;

const SLIDE: Pace = Pace {
    span: HostPanes::SLIDE,
    curve: Easing::Bezier(CubicBezier::ZEN),
};

#[derive(IntoElement)]
pub struct HostPanes {
    id: ElementId,
    shown: AnyElement,
    leaving: Option<LeavingPane>,
}

impl HostPanes {
    pub const SLIDE: Duration = Duration::from_millis(340);

    pub fn new(
        id: impl Into<ElementId>,
        shown: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            shown: shown.into_any_element(),
            leaving: None,
        }
    }

    pub fn slides_for(cx: &App) -> Duration {
        WantedMotion::of(cx).span(Self::SLIDE)
    }

    pub fn leaving(
        mut self,
        leaving: Option<LeavingPane>,
    ) -> Self {
        self.leaving = leaving;
        self
    }
}

impl RenderOnce for HostPanes {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let slid = self.leaving.map(|leaving| {
            let stage = leaving.stage;
            let slide_id = child_id(&self.id, &leaving.name);
            let progress = followed(slide_id, stage.held(), stage.rest(), SLIDE, window, cx);
            (leaving.pane, leaving.towards.sign(), progress)
        });
        let rest = slid
            .as_ref()
            .map_or(0.0, |(_, sign, progress)| sign * (1.0 - progress));
        let leaving = slid.map(|(pane, sign, progress)| pane_at(-sign * progress).child(pane));
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .child(pane_at(rest).child(self.shown))
            .children(leaving)
    }
}

fn pane_at(widths: f32) -> Div {
    div().absolute().top_0().left(relative(widths)).size_full()
}
