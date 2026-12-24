use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, ClickEvent, ElementId, FontWeight, SharedString, Window};

use crate::inspect::{probe, Kind};
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus::keyed_focus;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable};
use crate::style::tab_place::keyboard_holder::note_the_holder;

const PADDING: f32 = 16.0;
const GAP: f32 = 6.0;
const SMALL_TEXT: f32 = 12.0;

#[derive(IntoElement)]
pub struct UnloadedTile {
    id: ElementId,
    width: f32,
    name: SharedString,
    failure: SharedString,
    retry: SharedString,
    on_click: ClickFn,
}

impl UnloadedTile {
    pub fn new(
        id: impl Into<ElementId>,
        width: f32,
        name: impl Into<SharedString>,
        failure: impl Into<SharedString>,
        retry: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            width,
            name: name.into(),
            failure: failure.into(),
            retry: retry.into(),
            on_click: Rc::new(on_click),
        }
    }
}

impl RenderOnce for UnloadedTile {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let spoken = format!("{}. {}", self.name, self.retry);
        let reported = probe(self.id.to_string(), Kind::Button, spoken, true, "");
        let focus = keyed_focus(&self.id, window, cx);
        note_the_holder(&self.id, &focus, window, cx);
        let pressable = Pressable {
            id: self.id,
            enabled: true,
            ring: FocusRing::around(palette.tint, 0.0, 0.0),
            on_click: Some(self.on_click),
        };
        let small = |words: SharedString| div().text_size(px(SMALL_TEXT)).child(words);
        pressable
            .element(window, cx)
            .w(px(self.width))
            .h(px(self.width / 2.0))
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(GAP))
            .p(px(PADDING))
            .border_1()
            .border_dashed()
            .border_color(palette.line)
            .child(div().font_weight(FontWeight::BOLD).child(self.name))
            .child(small(self.failure).text_color(palette.destructive))
            .child(small(self.retry).text_color(palette.muted_foreground))
            .child(reported)
    }
}
