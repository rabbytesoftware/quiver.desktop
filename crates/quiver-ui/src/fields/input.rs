use gpui::prelude::*;
use gpui::{
    div, font, px, App, Div, ElementId, Entity, Focusable, Font, FontWeight, Hsla, Stateful,
    StyleRefinement, TextRun, Window,
};
use gpui_component::input::{Copy as CopyText, Cut as CutText, Input as Editor, SelectAll};
pub use gpui_component::input::{InputEvent, InputState};
use quiver_theme::{FontFamily, Radius};

use crate::fields::input_look::InputLook;
use crate::fields::on_its_baseline::on_its_baseline;
use crate::fields::one_line::one_line;
use crate::fields::shown_in_focus::shown_in_focus;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::palette::Palette;
use crate::style::pressable::DISABLED_OPACITY;
use crate::style::style_merge;

const TEXT: f32 = 13.0;
const BORDER: f32 = 1.0;
const SETTING_WIDTH: f32 = 96.0;
const ROW_WIDTH: f32 = 220.0;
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
    pub const HINT_OPACITY: f32 = 0.8;

    fn line(
        &self,
        palette: &Palette,
        window: &Window,
        cx: &App,
    ) -> Hsla {
        if self.state.focus_handle(cx).is_focused(window) {
            return palette.foreground;
        }
        if self.is_invalid {
            return palette.destructive;
        }
        self.look.line(palette)
    }

    fn editor(
        &self,
        window: &Window,
        cx: &App,
    ) -> Div {
        let is_empty = self.state.read(cx).value().is_empty();
        let editor = Editor::new(&self.state)
            .when(is_empty, |editor| editor.opacity(Self::HINT_OPACITY))
            .appearance(false)
            .bordered(false)
            .focus_bordered(false)
            .disabled(self.is_disabled)
            .text_size(px(TEXT))
            .px_0()
            .h_full();
        on_its_baseline(editor, window).size_full()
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
        let (line, editor) = (self.line(&palette, window, cx), self.editor(window, cx));
        let selector = self.id.to_string();
        let shown = shown_in_focus(&self.id, &self.state, BORDER, window, cx);
        let field = one_line(div().id(self.id))
            .debug_selector(move || selector)
            .relative()
            .children(shown)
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
    editor: Div,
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
    mono(field)
        .w(px(SETTING_WIDTH))
        .pr(px(look.padding() - BORDER - EDITOR_ROOM))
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

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::TestAppContext;
    use gpui_component::Root;
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    #[gpui::test]
    fn the_line_is_strong_while_the_field_has_the_keyboard(cx: &mut TestAppContext) {
        let tokens = Tokens::neutral(Mode::Light, Backing::Opaque);
        cx.update(|cx| crate::install(cx, Mode::Light, Backing::Opaque, &tokens));
        let palette = Palette::of(&tokens);
        let slot = Rc::new(RefCell::new(None));
        let built = slot.clone();
        let (_, cx) = cx.add_window_view(move |window, cx| {
            let state = cx.new(|cx| InputState::new(window, cx));
            built.replace(Some(state.clone()));
            Root::new(state, window, cx)
        });
        let state = slot.take().unwrap();
        let line = |is_invalid, window: &Window, cx: &App| {
            let field = Input::new("field", &state).invalid(is_invalid);
            field.line(&palette, window, cx)
        };
        let usual = InputLook::default().line(&palette);
        let lines = cx.update(|window, cx| [false, true].map(|it| line(it, window, cx)));
        assert_eq!(lines, [usual, palette.destructive]);
        cx.update(|window, cx| window.focus(&state.focus_handle(cx)));
        let lines = cx.update(|window, cx| [false, true].map(|it| line(it, window, cx)));
        assert_eq!(lines, [palette.foreground; 2]);
    }
}
