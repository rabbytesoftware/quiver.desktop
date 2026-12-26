use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, App, Div, ElementId, Entity, Focusable, FontWeight, Hsla, SharedString, Stateful,
    Window,
};
use gpui_component::input::{Backspace, Escape, Input as Editor};
use quiver_theme::Radius;

use crate::fields::input::InputState;
use crate::fields::on_its_baseline::on_its_baseline;
use crate::fields::one_line::one_line;
use crate::fields::path_part::PathPart;
use crate::fields::shown_in_focus::shown_in_focus;
use crate::inspect::{probe, Kind};
use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::ids::child_id;
use crate::style::palette::Palette;
use crate::text::cut_text::CutText;

const HEIGHT: f32 = 34.0;
const NO_BORDER: f32 = 0.0;
const LEFT: f32 = 10.0;
const RIGHT: f32 = 5.0;
const GAP: f32 = 8.0;
const WORDS_PADDING: f32 = 2.0;
const PAGE_HINT_OPACITY: f32 = 0.9;
const TEXT: f32 = 13.0;
const PAGE_HEIGHT: f32 = 30.0;
const PAGE_CORNER: f32 = 9.0;
const PAGE_TEXT: f32 = 12.5;
const ICON: f32 = 16.0;
const PAGE_ICON: f32 = 12.0;
const WASH: f32 = 0.07;
const CLEAR_ICON: f32 = 12.0;
const CLEAR_PADDING: f32 = 6.0;
const CLEAR_HOVER: f32 = 0.12;

type ActFn = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct SearchInput {
    id: ElementId,
    state: Entity<InputState>,
    path: Vec<PathPart>,
    is_on_page: bool,
    is_tall: bool,
    still_hint: Option<SharedString>,
    field_probe: Option<SharedString>,
    clear_probe: Option<SharedString>,
    on_clear: Option<ActFn>,
    on_backspace_when_empty: Option<ActFn>,
    on_escape: Option<ActFn>,
}

impl SearchInput {
    pub fn new(
        id: impl Into<ElementId>,
        state: &Entity<InputState>,
    ) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            path: Vec::new(),
            is_on_page: false,
            is_tall: false,
            still_hint: None,
            field_probe: None,
            clear_probe: None,
            on_clear: None,
            on_backspace_when_empty: None,
            on_escape: None,
        }
    }

    pub fn on_clear(
        mut self,
        act: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_clear = Some(Rc::new(act));
        self
    }

    pub fn on_backspace_when_empty(
        mut self,
        act: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_backspace_when_empty = Some(Rc::new(act));
        self
    }

    pub fn on_escape(
        mut self,
        act: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_escape = Some(Rc::new(act));
        self
    }

    fn clears(&self) -> ActFn {
        let state = self.state.clone();
        self.on_clear.clone().unwrap_or_else(|| {
            Rc::new(move |window, cx| {
                state.update(cx, |state, cx| state.set_value("", window, cx));
            })
        })
    }

    pub fn path(
        mut self,
        path: Vec<PathPart>,
    ) -> Self {
        self.path = path;
        self
    }

    pub fn on_page(mut self) -> Self {
        self.is_on_page = true;
        self
    }

    pub fn tall(mut self) -> Self {
        self.is_tall = true;
        self
    }

    pub fn still(
        mut self,
        hint: Option<SharedString>,
    ) -> Self {
        self.still_hint = hint;
        self
    }

    pub fn probes(
        mut self,
        field: impl Into<SharedString>,
        clear: impl Into<SharedString>,
    ) -> Self {
        self.field_probe = Some(field.into());
        self.clear_probe = Some(clear.into());
        self
    }

    fn wash(
        &self,
        palette: &Palette,
        wash: Hsla,
    ) -> Hsla {
        match self.is_on_page {
            true => wash,
            false => palette.on_glass(wash),
        }
    }

    fn clear_button(
        &self,
        palette: &Palette,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let clear = self.clears();
        let (wash, ink) = (
            self.wash(palette, palette.sidebar_foreground.opacity(CLEAR_HOVER)),
            palette.sidebar_foreground,
        );
        let id = child_id(&self.id, "clear");
        let over = PointerGlide::over(&id, Pace::ROW_HOVER, window, cx);
        let selector = id.to_string();
        div()
            .id(id)
            .debug_selector(move || selector)
            .relative()
            .flex_none()
            .p(px(CLEAR_PADDING))
            .rounded(px(Radius::ROW))
            .text_color(over.color(palette.sidebar_muted_foreground, ink))
            .bg(over.wash(wash))
            .cursor_pointer()
            .child(over.watcher())
            .on_click(move |_, window, cx| clear(window, cx))
            .child(Icon::new(IconName::X).size(CLEAR_ICON))
            .children(
                self.clear_probe
                    .clone()
                    .map(|id| probe(id, Kind::Button, "Clear search", true, "")),
            )
    }
}

impl RenderOnce for SearchInput {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let shown = shown_in_focus(&self.id, &self.state, NO_BORDER, window, cx);
        let state = self.state.read(cx);
        let value = state.value();
        let is_focused = state.focus_handle(cx).is_focused(window);
        let is_bare = value.is_empty() && self.path.is_empty();
        let (ink, quiet) = match self.is_on_page {
            true => (palette.foreground, palette.muted_foreground),
            false => (palette.sidebar_foreground, palette.sidebar_muted_foreground),
        };
        let wash = self.wash(&palette, ink.opacity(WASH));
        let clear = (!is_bare).then(|| self.clear_button(&palette, window, cx));
        let (edited, leave) = (self.state.clone(), self.on_backspace_when_empty);
        let field_probe = self
            .field_probe
            .map(|id| probe(id, Kind::Input, "Search", true, seen(&value, is_focused)));
        let is_low = self.is_on_page && !self.is_tall;
        let [height, corner, text, icon] = match is_low {
            true => [PAGE_HEIGHT, PAGE_CORNER, PAGE_TEXT, PAGE_ICON],
            false => [HEIGHT, Radius::FIELD, TEXT, ICON],
        };
        let hint_opacity = match self.is_on_page && value.is_empty() {
            true => PAGE_HINT_OPACITY,
            false => 1.0,
        };
        let hint = self.still_hint.map(|hint| {
            let hint = div().text_color(quiet).child(CutText::new(hint));
            hint.into_any_element()
        });
        let editor = Editor::new(&self.state)
            .appearance(false)
            .bordered(false)
            .focus_bordered(false)
            .px_0()
            .text_size(px(text));
        let words = hint.unwrap_or_else(|| on_its_baseline(editor, window).into_any_element());
        let selector = self.id.to_string();
        one_line(div().id(self.id))
            .debug_selector(move || selector)
            .when_some(leave, |field, leave| {
                field.capture_action(move |_: &Backspace, window, cx| {
                    leave_when_empty(&edited, &leave, window, cx);
                })
            })
            .when_some(self.on_escape, |field, escape| {
                field.capture_action(move |_: &Escape, window, cx| escape(window, cx))
            })
            .relative()
            .flex()
            .items_center()
            .gap(px(GAP))
            .w_full()
            .h(px(height))
            .pl(px(LEFT))
            .pr(px(RIGHT))
            .rounded(px(corner))
            .bg(wash)
            .text_color(ink)
            .text_size(px(text))
            .font_weight(FontWeight::MEDIUM)
            .child(Icon::new(IconName::MagnifyingGlass).size(icon).color(quiet))
            .children(self.path)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(px(WORDS_PADDING))
                    .opacity(hint_opacity)
                    .child(words),
            )
            .children(clear)
            .children(shown)
            .children(field_probe)
    }
}

fn leave_when_empty(
    edited: &Entity<InputState>,
    leave: &ActFn,
    window: &mut Window,
    cx: &mut App,
) {
    if edited.read(cx).value().is_empty() {
        leave(window, cx);
    }
}

fn seen(
    value: &str,
    is_focused: bool,
) -> String {
    if is_focused {
        return format!("{value} [focused]");
    }
    value.to_owned()
}
