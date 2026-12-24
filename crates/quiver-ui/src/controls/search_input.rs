use gpui::prelude::*;
use gpui::{
    div, px, AnyElement, App, Div, ElementId, Entity, Focusable, FontWeight, SharedString,
    Stateful, Window,
};
use gpui_component::input::Input as Editor;
use quiver_theme::Radius;

use crate::controls::input::InputState;
use crate::inspect::{probe, Kind};
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::ids::child_id;
use crate::style::palette::Palette;
use crate::style::theme::ActiveQuiver;

const HEIGHT: f32 = 34.0;
const LEFT: f32 = 10.0;
const RIGHT: f32 = 5.0;
const GAP: f32 = 8.0;
const TEXT: f32 = 13.0;
const WASH: f32 = 0.07;
const PATH_GAP: f32 = 6.0;
const SLASH_OPACITY: f32 = 0.55;
const SLASH_MARGIN: f32 = 2.0;
const CLEAR_ICON: f32 = 12.0;
const CLEAR_PADDING: f32 = 6.0;
const CLEAR_HOVER: f32 = 0.12;

pub struct PathPart {
    picture: AnyElement,
    name: SharedString,
}

impl PathPart {
    pub fn new(
        picture: impl IntoElement,
        name: impl Into<SharedString>,
    ) -> Self {
        Self {
            picture: picture.into_any_element(),
            name: name.into(),
        }
    }
}

#[derive(IntoElement)]
pub struct SearchInput {
    id: ElementId,
    state: Entity<InputState>,
    path: Vec<PathPart>,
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
        div()
            .id(child_id(&self.id, "clear"))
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
        let field_probe = self.field_probe.map(|id| {
            let seen = if is_focused {
                format!("{value} [focused]")
            } else {
                value.to_string()
            };
            probe(id, Kind::Input, "Search", true, seen)
        });
        let editor = Editor::new(&self.state)
            .appearance(false)
            .bordered(false)
            .focus_bordered(false)
            .px_0()
            .text_size(px(TEXT));
        div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .gap(px(GAP))
            .w_full()
            .h(px(HEIGHT))
            .pl(px(LEFT))
            .pr(px(RIGHT))
            .rounded(px(Radius::FIELD))
            .bg(palette.sidebar_foreground.opacity(WASH))
            .text_color(palette.sidebar_foreground)
            .text_size(px(TEXT))
            .font_weight(FontWeight::MEDIUM)
            .child(Icon::new(IconName::MagnifyingGlass).color(palette.sidebar_muted_foreground))
            .children(self.path.into_iter().map(|part| path_part(part, &palette)))
            .child(div().flex_1().min_w_0().child(editor))
            .children(clear)
            .children(field_probe)
    }
}

fn path_part(
    part: PathPart,
    palette: &Palette,
) -> impl IntoElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(PATH_GAP))
        .whitespace_nowrap()
        .text_color(palette.sidebar_muted_foreground)
        .child(part.picture)
        .child(part.name)
        .child(div().ml(px(SLASH_MARGIN)).opacity(SLASH_OPACITY).child("/"))
}
