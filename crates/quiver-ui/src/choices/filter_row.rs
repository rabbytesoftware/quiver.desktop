use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, ClickEvent, ElementId, FontWeight, SharedString, Window};
use quiver_theme::{FontFamily, Radius};

use crate::inspect::{probe, Kind};
use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable};
use crate::text::cut_text::CutText;
use crate::text::words::words;

const HEIGHT: f32 = 30.0;
const PADDING: f32 = 8.0;
const GAP: f32 = 8.0;
const TEXT: f32 = 13.0;
const COUNT_TEXT: f32 = 10.5;

#[derive(IntoElement)]
pub struct FilterRow {
    id: ElementId,
    label: SharedString,
    count: usize,
    picture: Option<AnyElement>,
    is_selected: bool,
    is_dim: bool,
    on_click: ClickFn,
}

impl FilterRow {
    pub const HEIGHT: f32 = HEIGHT;
    pub const PADDING: f32 = PADDING;
    pub const PICTURE: f32 = 16.0;

    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        count: usize,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            count,
            picture: None,
            is_selected: false,
            is_dim: false,
            on_click: Rc::new(on_click),
        }
    }

    pub fn picture(
        mut self,
        picture: impl IntoElement,
    ) -> Self {
        self.picture = Some(picture.into_any_element());
        self
    }

    pub fn selected(
        mut self,
        is_selected: bool,
    ) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn dim(
        mut self,
        is_dim: bool,
    ) -> Self {
        self.is_dim = is_dim;
        self
    }
}

impl RenderOnce for FilterRow {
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
        let spoken = format!("{} {}", self.label, self.count);
        let reported = probe(self.id.to_string(), Kind::Button, spoken, true, state);
        let over = PointerGlide::over(&self.id, Pace::CONTROL_HOVER, window, cx);
        let pressable = Pressable {
            id: self.id,
            enabled: true,
            ring: FocusRing::around(palette.tint, Radius::CONTROL, 0.0),
            on_click: Some(self.on_click),
        };
        let count = div()
            .flex_none()
            .font_family(FontFamily::Mono.family())
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(COUNT_TEXT))
            .text_color(palette.muted_foreground)
            .child(words(self.count.to_string()));
        let row = pressable
            .element(window, cx)
            .w_full()
            .flex()
            .items_center()
            .gap(px(GAP))
            .h(px(HEIGHT))
            .px(px(PADDING))
            .rounded(px(Radius::CONTROL))
            .text_size(px(TEXT))
            .when(self.is_dim, |row| row.text_color(palette.muted_foreground))
            .children(self.picture)
            .child(div().flex_1().min_w_0().child(CutText::new(self.label)))
            .child(count)
            .child(over.watcher())
            .child(reported);
        if self.is_selected {
            return row
                .bg(palette.soft_strong)
                .font_weight(FontWeight::SEMIBOLD);
        }
        row.bg(over.wash(palette.soft))
    }
}
