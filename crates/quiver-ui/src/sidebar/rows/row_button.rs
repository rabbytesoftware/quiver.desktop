use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{px, App, ClickEvent, ElementId, SharedString, Window};
use quiver_theme::Radius;

use crate::inspect::{probe, Kind};
use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::glide::glided;
use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::sidebar::rows::row_look::RowLook;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::ids::child_id;
use crate::style::pressable::{ClickFn, Pressable};

const PADDING: f32 = 6.0;
const ICON: f32 = 12.0;
const HOVER_WASH: f32 = 0.12;
pub(crate) const TURN: Pace = Pace {
    span: Duration::from_millis(180),
    curve: Easing::Bezier(CubicBezier::EASE_IN_OUT),
};

#[derive(IntoElement)]
pub struct RowButton {
    id: ElementId,
    label: SharedString,
    icon: IconName,
    turned: f32,
    row: RowLook,
    on_click: Option<ClickFn>,
}

impl RowButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: IconName,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            turned: 0.0,
            row: RowLook::Plain,
            on_click: None,
        }
    }

    pub fn caret(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        is_open: bool,
    ) -> Self {
        Self {
            turned: f32::from(u8::from(is_open)),
            ..Self::new(id, label, IconName::CaretRightBold)
        }
    }

    pub fn on_a_row(
        mut self,
        look: RowLook,
    ) -> Self {
        self.row = look;
        self
    }

    pub fn on_click(
        mut self,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(act));
        self
    }
}

impl RenderOnce for RowButton {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let turn = glided(child_id(&self.id, "turn"), self.turned, TURN, window, cx);
        let palette = cx.quiver().palette;
        let (ink, quiet) = (palette.sidebar_foreground, palette.sidebar_muted_foreground);
        let over = PointerGlide::over(&self.id, Pace::ROW_HOVER, window, cx);
        let reported = probe(self.id.to_string(), Kind::Button, self.label, true, "");
        let button = Pressable {
            id: self.id,
            enabled: true,
            ring: FocusRing::around(palette.tint, Radius::ROW, 0.0),
            on_click: self.on_click.map(kept_to_itself),
        };
        button
            .element(window, cx)
            .p(px(PADDING))
            .rounded(px(Radius::ROW))
            .text_color(over.color(quiet, ink))
            .bg(over.wash(self.row.washed(ink.opacity(HOVER_WASH), &palette)))
            .child(over.watcher())
            .child(Icon::new(self.icon).size(ICON).rotate(turn * FRAC_PI_2))
            .child(reported)
    }
}

fn kept_to_itself(act: ClickFn) -> ClickFn {
    Rc::new(move |event, window, cx| {
        cx.stop_propagation();
        act(event, window, cx);
    })
}
