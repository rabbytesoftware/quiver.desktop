use gpui::prelude::*;
use gpui::{
    div, font, px, App, Div, ElementId, Entity, Font, FontWeight, Hsla, Pixels, Stateful,
    StyleRefinement, TextRun, Window,
};
use gpui_component::input::Input as Editor;
pub use gpui_component::input::{InputEvent, InputState};
use quiver_theme::{FontFamily, Radius};

use crate::style::focus::keyed_container_focus;
use crate::style::pressable::DISABLED_OPACITY;
use crate::style::style_merge;
use crate::style::theme::ActiveQuiver;

const HEIGHT: f32 = 36.0;
const TEXT: f32 = 13.0;
const BORDER: f32 = 1.0;
const SETTING_WIDTH: f32 = 96.0;
const CARET_ROOM: Pixels = px(4.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputLook {
    #[default]
    Dialog,
    Setting,
}

#[derive(IntoElement)]
pub struct Input {
    id: ElementId,
    state: Entity<InputState>,
    look: InputLook,
    is_disabled: bool,
    is_invalid: bool,
    style: StyleRefinement,
}

impl Input {
    pub fn new(
        id: impl Into<ElementId>,
        state: &Entity<InputState>,
    ) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            look: InputLook::default(),
            is_disabled: false,
            is_invalid: false,
            style: StyleRefinement::default(),
        }
    }

    pub fn look(
        mut self,
        look: InputLook,
    ) -> Self {
        self.look = look;
        self
    }

    pub fn disabled(
        mut self,
        is_disabled: bool,
    ) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn invalid(
        mut self,
        is_invalid: bool,
    ) -> Self {
        self.is_invalid = is_invalid;
        self
    }
}

impl Styled for Input {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Input {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let within = keyed_container_focus(&self.id, window, cx);
        let selector = self.id.to_string();
        let focused_line = palette.foreground;
        let (line, padding) = match self.look {
            InputLook::Dialog => (palette.foreground.opacity(0.12), 10.0),
            InputLook::Setting => (palette.line, 12.0),
        };
        let line = if self.is_invalid {
            palette.destructive
        } else {
            line
        };
        let editor = Editor::new(&self.state)
            .appearance(false)
            .bordered(false)
            .focus_bordered(false)
            .disabled(self.is_disabled)
            .px_0()
            .h_full();
        let mut field = div()
            .id(self.id)
            .debug_selector(move || selector)
            .track_focus(&within)
            .flex()
            .items_center()
            .min_w_0()
            .h(px(HEIGHT))
            .rounded(px(Radius::CONTROL))
            .border_1()
            .border_color(line)
            .text_size(px(TEXT))
            .text_color(palette.foreground)
            .in_focus(move |style| style.border_color(focused_line))
            .when(self.is_disabled, |field| field.opacity(DISABLED_OPACITY))
            .px(px(padding - BORDER))
            .map(|field| match self.look {
                InputLook::Dialog => field.w_full().bg(palette.solid).child(editor),
                InputLook::Setting => against_the_right(field, editor, &self.state, window, cx),
            });
        style_merge::apply(field.style(), &self.style);
        field
    }
}

fn against_the_right(
    field: Stateful<Div>,
    editor: Editor,
    state: &Entity<InputState>,
    window: &Window,
    cx: &App,
) -> Stateful<Div> {
    let value = state.read(cx).value();
    let font = Font {
        weight: FontWeight::MEDIUM,
        ..font(FontFamily::Mono.family())
    };
    let run = TextRun {
        len: value.len(),
        font,
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window
        .text_system()
        .shape_line(value, px(TEXT), &[run], None);
    let focused = state.clone();
    field
        .w(px(SETTING_WIDTH))
        .justify_end()
        .font_weight(FontWeight::MEDIUM)
        .font_family(FontFamily::Mono.family())
        .on_click(move |_, window, cx| focused.update(cx, |state, cx| state.focus(window, cx)))
        .child(
            div()
                .w(line.width + CARET_ROOM)
                .max_w_full()
                .h_full()
                .child(editor),
        )
}
