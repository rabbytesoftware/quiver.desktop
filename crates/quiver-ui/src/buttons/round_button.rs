use std::rc::Rc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{px, App, ClickEvent, ElementId, Hsla, SharedString, Window};

use crate::inspect::{probe, Kind};
use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::glide::glided;
use crate::motion::pace::Pace;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::focus_ring::FocusRing;
use crate::style::ids::child_id;
use crate::style::pressable::{ClickFn, Pressable};
use crate::surfaces::tooltips::tip::tooltip;
use crate::surfaces::tooltips::tip_ext::TipExt;

const ICON: f32 = 20.0;
const WASH: f32 = 0.2;
const HOVERED_WASH: f32 = 0.34;
const WASH_ON_PICTURE: f32 = 0.18;
const TURN: f32 = std::f32::consts::FRAC_PI_4;
const PACE: Pace = Pace {
    span: Duration::from_millis(150),
    curve: Easing::Bezier(CubicBezier::new(0.25, 0.1, 0.25, 1.0)),
};

#[derive(IntoElement)]
pub struct RoundButton {
    id: ElementId,
    icon: IconName,
    label: SharedString,
    ink: Hsla,
    side: f32,
    is_on_picture: bool,
    on_click: ClickFn,
}

impl RoundButton {
    pub fn new(
        id: impl Into<ElementId>,
        icon: IconName,
        label: impl Into<SharedString>,
        ink: Hsla,
        side: f32,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            label: label.into(),
            ink,
            side,
            is_on_picture: false,
            on_click: Rc::new(on_click),
        }
    }

    pub fn on_picture(
        mut self,
        is_on_picture: bool,
    ) -> Self {
        self.is_on_picture = is_on_picture;
        self
    }

    fn wash(
        &self,
        turn: f32,
    ) -> f32 {
        match self.is_on_picture {
            true => WASH_ON_PICTURE,
            false => WASH + (HOVERED_WASH - WASH) * turn / TURN,
        }
    }
}

impl RenderOnce for RoundButton {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let hovered = window.use_keyed_state(child_id(&self.id, "hovered"), cx, |_, _| false);
        let wanted = match *hovered.read(cx) {
            true => TURN,
            false => 0.0,
        };
        let turn = glided(child_id(&self.id, "turn"), wanted, PACE, window, cx);
        let wash = self.ink.opacity(self.wash(turn));
        let reported = probe(
            self.id.to_string(),
            Kind::Button,
            self.label.clone(),
            true,
            "",
        );
        let pressable = Pressable {
            id: self.id,
            enabled: true,
            ring: FocusRing::around(self.ink, self.side / 2.0, 0.0),
            on_click: Some(self.on_click),
        };
        pressable
            .element(window, cx)
            .flex()
            .items_center()
            .justify_center()
            .size(px(self.side))
            .rounded_full()
            .bg(wash)
            .text_color(self.ink)
            .on_hover(move |is_hovered, _, cx| {
                hovered.update(cx, |hovered, cx| {
                    *hovered = *is_hovered;
                    cx.notify();
                });
            })
            .child(Icon::new(self.icon).size(px(ICON)).rotate(turn))
            .child(reported)
            .tip(tooltip(self.label))
    }
}
