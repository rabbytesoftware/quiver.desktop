use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, ClickEvent, ElementId, FontWeight, Hsla, SharedString, Window};
use quiver_theme::Radius;

use crate::inspect::{probe, Kind};
use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::sidebar::rows::row_look::hover_wash;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable, DISABLED_OPACITY};
use crate::text::cut_text::CutText;

const HEIGHT: f32 = 36.0;
const GAP: f32 = 8.0;
const TEXT: f32 = 13.0;
const ICON: f32 = 14.0;

#[derive(IntoElement)]
pub struct FootButton {
    id: ElementId,
    label: SharedString,
    icon: IconName,
    icon_size: f32,
    gap: f32,
    wash: Option<Hsla>,
    is_enabled: bool,
    on_click: ClickFn,
}

impl FootButton {
    pub fn new(
        id: impl Into<ElementId>,
        icon: IconName,
        label: impl Into<SharedString>,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            icon_size: ICON,
            gap: GAP,
            wash: None,
            is_enabled: true,
            on_click: Rc::new(act),
        }
    }

    pub fn enabled(
        mut self,
        is_enabled: bool,
    ) -> Self {
        self.is_enabled = is_enabled;
        self
    }

    pub(crate) fn wash(
        mut self,
        wash: Hsla,
    ) -> Self {
        self.wash = Some(wash);
        self
    }

    pub(crate) fn spaced(
        mut self,
        icon_size: f32,
        gap: f32,
    ) -> Self {
        self.icon_size = icon_size;
        self.gap = gap;
        self
    }
}

impl RenderOnce for FootButton {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let wash = self.wash.unwrap_or_else(|| hover_wash(&palette));
        let over = PointerGlide::over(&self.id, Pace::ROW_HOVER, window, cx);
        let said = self.id.to_string();
        let button = Pressable {
            id: self.id,
            enabled: self.is_enabled,
            ring: FocusRing::around(palette.tint, Radius::ROW, 0.0),
            on_click: Some(self.on_click),
        };
        button
            .element(window, cx)
            .flex_1()
            .min_w_0()
            .h(px(HEIGHT))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(self.gap))
            .rounded(px(Radius::ROW))
            .text_size(px(TEXT))
            .font_weight(FontWeight::MEDIUM)
            .when(self.is_enabled, |button| {
                button.bg(over.wash(wash)).child(over.watcher())
            })
            .when(!self.is_enabled, |button| button.opacity(DISABLED_OPACITY))
            .child(Icon::new(self.icon).size(self.icon_size))
            .child(div().min_w_0().child(CutText::new(self.label.clone())))
            .child(probe(said, Kind::Button, self.label, self.is_enabled, ""))
    }
}
