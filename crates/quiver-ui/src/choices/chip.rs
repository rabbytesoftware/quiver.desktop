use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, ClickEvent, ElementId, FontWeight, SharedString, Window};
use quiver_theme::{FontFamily, Radius};

use crate::inspect::{probe, Kind};
use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable};
use crate::text::words::words;

const HEIGHT: f32 = 28.0;
const PADDING: f32 = 12.0;
const GAP: f32 = 6.0;
const TEXT: f32 = 12.0;
const ICON: f32 = 12.0;
const COUNT_TEXT: f32 = 10.0;
const COUNT_OPACITY: f32 = 0.7;

#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    count: Option<usize>,
    is_selected: bool,
    on_click: Option<ClickFn>,
}

impl Chip {
    pub const HEIGHT: f32 = HEIGHT;

    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            count: None,
            is_selected: false,
            on_click: None,
        }
    }

    pub fn icon(
        mut self,
        icon: IconName,
    ) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn count(
        mut self,
        count: usize,
    ) -> Self {
        self.count = Some(count);
        self
    }

    fn spoken(&self) -> SharedString {
        match self.count {
            Some(count) => format!("{} {count}", self.label).into(),
            None => self.label.clone(),
        }
    }

    pub fn selected(
        mut self,
        is_selected: bool,
    ) -> Self {
        self.is_selected = is_selected;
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

impl RenderOnce for Chip {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let state = match self.is_selected {
            true => "selected",
            false => "",
        };
        let reported = probe(self.id.to_string(), Kind::Tab, self.spoken(), true, state);
        let selector = self.id.to_string();
        let over = PointerGlide::over(&self.id, Pace::CONTROL_HOVER, window, cx);
        let base = Pressable {
            id: self.id,
            enabled: true,
            ring: FocusRing::around(palette.tint, Radius::CONTROL, 0.0),
            on_click: self.on_click,
        };
        let chip = base
            .element(window, cx)
            .debug_selector(move || selector)
            .flex()
            .items_center()
            .gap(px(GAP))
            .h(px(HEIGHT))
            .px(px(PADDING))
            .rounded(px(Radius::CONTROL))
            .text_size(px(TEXT))
            .font_weight(FontWeight::SEMIBOLD)
            .whitespace_nowrap()
            .children(self.icon.map(|icon| Icon::new(icon).size(ICON)))
            .child(over.watcher())
            .child(words(self.label))
            .children(self.count.map(count))
            .child(reported);
        if self.is_selected {
            return chip.bg(palette.foreground).text_color(palette.solid);
        }
        chip.text_color(palette.foreground)
            .border_1()
            .border_color(palette.line)
            .px(px(PADDING - 1.0))
            .bg(over.wash(palette.soft))
    }
}

fn count(count: usize) -> impl IntoElement {
    div()
        .font_family(FontFamily::Mono.family())
        .font_weight(FontWeight::MEDIUM)
        .text_size(px(COUNT_TEXT))
        .opacity(COUNT_OPACITY)
        .child(words(count.to_string()))
}
