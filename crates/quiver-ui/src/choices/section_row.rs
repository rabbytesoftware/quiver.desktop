use std::rc::Rc;

use gpui::prelude::*;
use gpui::{px, App, ClickEvent, ElementId, FontWeight, SharedString, Window};
use quiver_theme::Radius;

use crate::inspect::{probe, Kind};
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable};

const HEIGHT: f32 = 36.0;
const PADDING: f32 = 8.0;
const GAP: f32 = 8.0;
const ICON: f32 = 16.0;
const TEXT: f32 = 14.0;

#[derive(IntoElement)]
pub struct SectionRow {
    id: ElementId,
    icon: IconName,
    title: SharedString,
    is_selected: bool,
    on_click: ClickFn,
}

impl SectionRow {
    pub fn new(
        id: impl Into<ElementId>,
        icon: IconName,
        title: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            title: title.into(),
            is_selected: false,
            on_click: Rc::new(on_click),
        }
    }

    pub fn selected(
        mut self,
        is_selected: bool,
    ) -> Self {
        self.is_selected = is_selected;
        self
    }
}

impl RenderOnce for SectionRow {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let (icon, state) = match self.is_selected {
            true => (palette.foreground, "selected"),
            false => (palette.muted_foreground, ""),
        };
        let title = self.title.clone();
        let reported = probe(self.id.to_string(), Kind::Tab, title, true, state);
        let pressable = Pressable {
            id: self.id,
            enabled: true,
            ring: FocusRing::around(palette.tint, Radius::CONTROL, 0.0),
            on_click: Some(self.on_click),
        };
        let row = pressable
            .element(window, cx)
            .flex()
            .items_center()
            .gap(px(GAP))
            .h(px(HEIGHT))
            .px(px(PADDING))
            .rounded(px(Radius::CONTROL))
            .text_size(px(TEXT))
            .child(Icon::new(self.icon).size(ICON).color(icon))
            .child(self.title)
            .child(reported);
        if self.is_selected {
            return row
                .bg(palette.soft_strong)
                .font_weight(FontWeight::SEMIBOLD);
        }
        row.hover(move |style| style.bg(palette.soft))
    }
}
