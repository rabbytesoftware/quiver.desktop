use gpui::prelude::*;
use gpui::{
    div, font, px, App, Div, ElementId, Entity, Font, FontWeight, Hsla, Stateful, StyleRefinement,
    TextRun, Window,
};
use gpui_component::input::{Copy as CopyText, Cut as CutText, Input as Editor, SelectAll};
pub use gpui_component::input::{InputEvent, InputState};
use quiver_theme::{FontFamily, Radius};

use crate::fields::input_look::InputLook;
use crate::fields::one_line::one_line;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus::keyed_container_focus;
use crate::style::palette::Palette;
use crate::style::pressable::DISABLED_OPACITY;
use crate::style::style_merge;

const TEXT: f32 = 13.0;
const BORDER: f32 = 1.0;
const SETTING_WIDTH: f32 = 96.0;
const ROW_WIDTH: f32 = 220.0;
const CARET_ROOM: f32 = 4.0;
const EDITOR_ROOM: f32 = 10.0;

#[derive(IntoElement)]
pub struct Input {
    id: ElementId,
    state: Entity<InputState>,
    look: InputLook,
    is_disabled: bool,
    is_invalid: bool,
    is_masked: bool,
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
            is_masked: false,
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

    pub fn masked(
        mut self,
        is_masked: bool,
    ) -> Self {
        self.is_masked = is_masked;
        self
    }
}

impl Input {
    fn line(
        &self,
        palette: &Palette,
    ) -> Hsla {
        if self.is_invalid {
            return palette.destructive;
        }
        self.look.line(palette)
    }

    fn editor(&self) -> Editor {
        Editor::new(&self.state)
            .appearance(false)
            .bordered(false)
            .focus_bordered(false)
            .disabled(self.is_disabled)
            .px_0()
            .h_full()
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
        let (line, editor) = (self.line(&palette), self.editor());
        let selector = self.id.to_string();
        let field = one_line(div().id(self.id))
            .debug_selector(move || selector)
            .track_focus(&within)
            .flex()
            .items_center()
            .min_w_0()
            .h(px(self.look.height()))
            .px(px(self.look.padding() - BORDER))
            .rounded(px(Radius::CONTROL))
            .border(px(BORDER))
            .border_color(line)
            .text_size(px(TEXT))
            .text_color(palette.foreground)
            .in_focus(move |style| style.border_color(palette.foreground))
            .when(self.is_disabled, |field| field.opacity(DISABLED_OPACITY))
            .when(self.is_masked, never_copied);
        let mut field = match self.look {
            InputLook::Dialog => field.w_full().bg(palette.solid).child(editor),
            InputLook::Row => mono(field).w(px(ROW_WIDTH)).child(editor),
            InputLook::Setting | InputLook::RowNumber => {
                against_the_right(field, editor, &self.state, self.look, window, cx)
            }
        };
        style_merge::apply(field.style(), &self.style);
        field
    }
}

fn never_copied(field: Stateful<Div>) -> Stateful<Div> {
    field
        .capture_action(|_: &CopyText, _, cx| cx.stop_propagation())
        .capture_action(|_: &CutText, _, cx| cx.stop_propagation())
}

fn mono(field: Stateful<Div>) -> Stateful<Div> {
    field
        .font_weight(FontWeight::MEDIUM)
        .font_family(FontFamily::Mono.family())
}

fn against_the_right(
    field: Stateful<Div>,
    editor: Editor,
    state: &Entity<InputState>,
    look: InputLook,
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
    let past_the_padding = EDITOR_ROOM - CARET_ROOM;
    mono(field)
        .w(px(SETTING_WIDTH))
        .pr(px(look.padding() - BORDER - past_the_padding))
        .justify_end()
        .on_click(move |_, window, cx| focused.update(cx, |state, cx| state.focus(window, cx)))
        .child(
            div()
                .w(line.width + px(EDITOR_ROOM))
                .max_w_full()
                .h_full()
                .child(editor),
        )
}

pub fn select_focused_text(
    window: &mut Window,
    cx: &mut App,
) {
    window.dispatch_action(Box::new(SelectAll), cx);
}
