use gpui::prelude::*;
use gpui::{
    div, px, App, Div, ElementId, Entity, Focusable, FontWeight, SharedString, Stateful, Window,
};
use gpui_component::input::Input as Editor;
use quiver_theme::Radius;

use crate::fields::input::InputState;
use crate::fields::path_part::PathPart;
use crate::inspect::{probe, Kind};
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::ids::child_id;
use crate::style::palette::Palette;

const HEIGHT: f32 = 34.0;
const LEFT: f32 = 10.0;
const RIGHT: f32 = 5.0;
const GAP: f32 = 8.0;
const TEXT: f32 = 13.0;
const PAGE_HEIGHT: f32 = 30.0;
const PAGE_CORNER: f32 = 9.0;
const PAGE_TEXT: f32 = 12.5;
const WASH: f32 = 0.07;
const CLEAR_ICON: f32 = 12.0;
const CLEAR_PADDING: f32 = 6.0;
const CLEAR_HOVER: f32 = 0.12;

#[derive(IntoElement)]
pub struct SearchInput {
    id: ElementId,
    state: Entity<InputState>,
    path: Vec<PathPart>,
    is_on_page: bool,
    is_tall: bool,
    field_probe: Option<SharedString>,
    clear_probe: Option<SharedString>,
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
            field_probe: None,
            clear_probe: None,
        }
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

    pub fn probes(
        mut self,
        field: impl Into<SharedString>,
        clear: impl Into<SharedString>,
    ) -> Self {
        self.field_probe = Some(field.into());
        self.clear_probe = Some(clear.into());
        self
    }

    fn clear_button(
        &self,
        palette: &Palette,
    ) -> Stateful<Div> {
        let state = self.state.clone();
        let (wash, ink) = (
            palette.sidebar_foreground.opacity(CLEAR_HOVER),
            palette.sidebar_foreground,
        );
        let id = child_id(&self.id, "clear");
        let selector = id.to_string();
        div()
            .id(id)
            .debug_selector(move || selector)
            .relative()
            .flex_none()
            .p(px(CLEAR_PADDING))
            .rounded(px(Radius::ROW))
            .text_color(palette.sidebar_muted_foreground)
            .cursor_pointer()
            .hover(move |style| style.bg(wash).text_color(ink))
            .on_click(move |_, window, cx| {
                state.update(cx, |state, cx| state.set_value("", window, cx));
            })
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
        let state = self.state.read(cx);
        let value = state.value();
        let is_focused = state.focus_handle(cx).is_focused(window);
        let clear = (!value.is_empty()).then(|| self.clear_button(&palette));
        let field_probe = self
            .field_probe
            .map(|id| probe(id, Kind::Input, "Search", true, seen(&value, is_focused)));
        let is_low = self.is_on_page && !self.is_tall;
        let [height, corner, text] = match is_low {
            true => [PAGE_HEIGHT, PAGE_CORNER, PAGE_TEXT],
            false => [HEIGHT, Radius::FIELD, TEXT],
        };
        let (ink, quiet) = match self.is_on_page {
            true => (palette.foreground, palette.muted_foreground),
            false => (palette.sidebar_foreground, palette.sidebar_muted_foreground),
        };
        let editor = Editor::new(&self.state)
            .appearance(false)
            .bordered(false)
            .focus_bordered(false)
            .px_0()
            .text_size(px(text));
        div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .gap(px(GAP))
            .w_full()
            .h(px(height))
            .pl(px(LEFT))
            .pr(px(RIGHT))
            .rounded(px(corner))
            .bg(ink.opacity(WASH))
            .text_color(ink)
            .text_size(px(text))
            .font_weight(FontWeight::MEDIUM)
            .child(Icon::new(IconName::MagnifyingGlass).color(quiet))
            .children(self.path)
            .child(div().flex_1().min_w_0().child(editor))
            .children(clear)
            .children(field_probe)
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
