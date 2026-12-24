use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, relative, AnyElement, App, Div, ElementId, Window};

use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::glide::followed;
use crate::motion::pace::Pace;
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
        let (shown_id, leaving_id) = (child_id(&self.id, "shown"), child_id(&self.id, "leaving"));
        let slide_id = child_id(&self.id, "slide");
        let slid = self.leaving.map(|leaving| {
            let stage = leaving.stage;
            let progress = followed(slide_id, stage.held(), stage.rest(), SLIDE, window, cx);
            (leaving.pane, leaving.towards.sign(), progress)
        });
        let rest = slid
            .as_ref()
            .map_or(0.0, |(_, sign, progress)| sign * (1.0 - progress));
        let leaving = slid.map(|(pane, sign, progress)| {
            pane_at(-sign * progress)
                .id(leaving_id)
                .child(pane)
                .child(div().absolute().top_0().left_0().size_full().occlude())
        });
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .child(pane_at(rest).id(shown_id).child(self.shown))
            .children(leaving)
    }
}

fn pane_at(widths: f32) -> Div {
    div().absolute().top_0().left(relative(widths)).size_full()
}
