use gpui::prelude::*;
use gpui::{div, px, App, Div, ElementId, Entity, Focusable, FontWeight, MouseButton, Window};
use gpui_component::input::Input as Editor;
use quiver_theme::{FontFamily, Radius};

use crate::fields::input::InputState;
use crate::fields::input_look::InputLook;
use crate::fields::one_line::one_line;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::palette::Palette;
use crate::text::words::words;

const SLOT: f32 = 32.0;
const GAP: f32 = 8.0;
const TEXT: f32 = 14.0;
const DASH: (f32, f32) = (12.0, 2.0);
const OUT_OF_SIGHT: f32 = 1.0;
const HALVES: usize = 2;

#[derive(IntoElement)]
pub struct CodeField {
    id: ElementId,
    state: Entity<InputState>,
    length: usize,
}

impl CodeField {
    pub fn new(
        id: impl Into<ElementId>,
        state: &Entity<InputState>,
        length: usize,
    ) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            length,
        }
    }

    fn slots(
        &self,
        window: &Window,
        cx: &App,
    ) -> Vec<Div> {
        let palette = cx.quiver().palette;
        let state = self.state.read(cx);
        let digits = state.value().chars().collect::<Vec<_>>();
        let is_focused = state.focus_handle(cx).is_focused(window);
        let next = is_focused.then_some(digits.len());
        let mut slots = Vec::with_capacity(self.length + 1);
        for at in 0..self.length {
            if at == self.length / HALVES {
                slots.push(dash(&palette));
            }
            let slot = slot(next == Some(at), &palette);
            slots.push(slot.children(digits.get(at).map(|digit| words(digit.to_string()))));
        }
        slots
    }
}

fn slot(
    is_next: bool,
    palette: &Palette,
) -> Div {
    let line = match is_next {
        true => palette.foreground,
        false => InputLook::Dialog.line(palette),
    };
    div()
        .flex_none()
        .size(px(SLOT))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(Radius::CONTROL))
        .border_1()
        .border_color(line)
        .font_family(FontFamily::Mono.family())
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(TEXT))
        .text_color(palette.foreground)
}

fn dash(palette: &Palette) -> Div {
    div()
        .flex_none()
        .w(px(DASH.0))
        .h(px(DASH.1))
        .rounded(px(DASH.1))
        .bg(InputLook::Dialog.line(palette))
}

impl RenderOnce for CodeField {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let slots = self.slots(window, cx);
        let selector = self.id.to_string();
        let (state, editor) = (self.state.clone(), Editor::new(&self.state));
        let editor = div()
            .absolute()
            .top_0()
            .left_0()
            .size(px(OUT_OF_SIGHT))
            .overflow_hidden()
            .opacity(0.0)
            .child(
                editor
                    .appearance(false)
                    .bordered(false)
                    .focus_bordered(false),
            );
        one_line(div().id(self.id))
            .debug_selector(move || selector)
            .relative()
            .flex()
            .items_center()
            .gap(px(GAP))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                state.update(cx, |state, cx| state.focus(window, cx));
                window.prevent_default();
            })
            .children(slots)
            .child(editor)
    }
}
