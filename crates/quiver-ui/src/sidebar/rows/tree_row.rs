use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, transparent_black, AnyElement, App, ClickEvent, Div, ElementId, FocusHandle,
    FontWeight, Hsla, Interactivity, SharedString, Stateful, StatefulInteractiveElement, Window,
};
use quiver_theme::{FontFamily, Radius};

use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::presses::{clicked, forget_a_press_on};
use crate::sidebar::rows::drop_line::DropLine;
use crate::sidebar::rows::row_look::{hover_wash, RowLook, BORDER};
use crate::sidebar::rows::row_title::RowTitle;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus::{keyed_focus, FocusableExt};
use crate::style::focus_ring::FocusRing;
use crate::style::ids::child_id;
use crate::style::pressable::ClickFn;
use crate::style::reveal::revealed;
use crate::style::tab_place::keeps_place::KeepsPlace;
use crate::style::tab_place::keyboard_holder::note_the_holder;
use crate::text::cut_text::CutText;

pub(super) const HEIGHT: f32 = 36.0;
pub(crate) const ROW_MARGIN_X: f32 = 6.0;
pub(crate) const ROW_MARGIN_Y: f32 = 2.0;
pub(super) const PADDING: f32 = 6.0;
pub(super) const GAP: f32 = 6.0;
pub(super) const PICTURE: f32 = 18.0;
pub(super) const TEXT: f32 = 13.0;
pub(super) const LINE: f32 = 16.0;
const NOTE_TEXT: f32 = 10.5;
const NOTE_LINE: f32 = 13.0;
const LIT: f32 = 1.0;
const DIMMED: f32 = 0.5;
pub(crate) const DRAGGED: f32 = 0.4;
const CARRIED_WIDTH: f32 = 236.0;

#[derive(IntoElement)]
pub struct TreeRow {
    base: Stateful<Div>,
    id: ElementId,
    look: RowLook,
    picture: AnyElement,
    title: RowTitle,
    note: Option<SharedString>,
    mark: Option<AnyElement>,
    trailing: Vec<AnyElement>,
    is_dimmed: bool,
    is_dragged: bool,
    line: Option<DropLine>,
    is_still: bool,
    focus: Option<FocusHandle>,
    on_click: Option<ClickFn>,
}

impl TreeRow {
    pub const PITCH: f32 = HEIGHT + 2.0 * ROW_MARGIN_Y;

    pub fn new(
        id: impl Into<ElementId>,
        picture: impl IntoElement,
        title: impl Into<RowTitle>,
    ) -> Self {
        let id = id.into();
        let selector = id.to_string();
        Self {
            id: id.clone(),
            base: div().id(id).debug_selector(move || selector),
            look: RowLook::default(),
            picture: picture.into_any_element(),
            title: title.into(),
            note: None,
            mark: None,
            trailing: Vec::new(),
            is_dimmed: false,
            is_dragged: false,
            line: None,
            is_still: false,
            focus: None,
            on_click: None,
        }
    }

    pub fn look(
        mut self,
        look: RowLook,
    ) -> Self {
        self.look = look;
        self
    }

    pub fn note(
        mut self,
        note: Option<SharedString>,
    ) -> Self {
        self.note = note;
        self
    }

    pub fn mark(
        mut self,
        mark: Option<impl IntoElement>,
    ) -> Self {
        self.mark = mark.map(IntoElement::into_any_element);
        self
    }

    pub fn trailing(
        mut self,
        trailing: impl IntoElement,
    ) -> Self {
        self.trailing.push(trailing.into_any_element());
        self
    }

    pub fn dimmed(
        mut self,
        is_dimmed: bool,
    ) -> Self {
        self.is_dimmed = is_dimmed;
        self
    }

    pub fn dragged(
        mut self,
        is_dragged: bool,
    ) -> Self {
        self.is_dragged = is_dragged;
        self
    }

    pub fn marked_above(
        mut self,
        is_marked: bool,
    ) -> Self {
        if is_marked {
            self.line = Some(DropLine::above_a_row());
        }
        self
    }

    pub fn marked_below(
        mut self,
        is_marked: bool,
    ) -> Self {
        if is_marked {
            self.line = Some(DropLine::below_a_row());
        }
        self
    }

    pub fn focus_through(
        mut self,
        focus: Option<FocusHandle>,
    ) -> Self {
        self.focus = focus;
        self
    }

    pub fn still(
        mut self,
        is_still: bool,
    ) -> Self {
        self.is_still = is_still;
        self
    }

    pub fn on_click(
        mut self,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(act));
        self
    }

    fn shows_trailing_at_rest(&self) -> bool {
        matches!(self.look, RowLook::Open | RowLook::Editing)
    }
}

impl InteractiveElement for TreeRow {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl StatefulInteractiveElement for TreeRow {}

impl ParentElement for TreeRow {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.base.extend(elements);
    }
}

impl RenderOnce for TreeRow {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let focus = self
            .focus
            .clone()
            .unwrap_or_else(|| keyed_focus(&self.id, window, cx));
        let ring = focus.is_focused(window).then(|| {
            let revealed = revealed(&self.id, window, cx);
            let ring = FocusRing::around(palette.tint, Radius::ROW, BORDER);
            ring.element().child(revealed)
        });
        note_the_holder(&self.id, &focus, window, cx);
        if !focus.is_focused(window) {
            forget_a_press_on(&focus, cx);
        }
        let over = PointerGlide::over(&self.id, Pace::ROW_HOVER, window, cx);
        let is_reached = over.is_there(cx) || focus.contains_focused(window, cx);
        let has_trailing = !self.trailing.is_empty();
        let shows_trailing = has_trailing && (self.shows_trailing_at_rest() || is_reached);
        let trailing = shows_trailing.then(|| {
            cluster(self.trailing).keeps_place(child_id(&self.id, "trailing"), window, cx)
        });
        let (look, wash) = (self.look, hover_wash(&palette));
        let [of_picture, of_name] = ["picture", "name"].map(|part| format!("{}.{part}", self.id));
        let opacity = match self.is_dimmed {
            true => DIMMED,
            false => LIT,
        };
        let row = self
            .base
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(GAP))
            .h(px(HEIGHT))
            .mx(px(ROW_MARGIN_X))
            .my(px(ROW_MARGIN_Y))
            .px(px(PADDING))
            .rounded(px(Radius::ROW))
            .border_1()
            .border_color(transparent_black())
            .text_size(px(TEXT))
            .font_weight(FontWeight::MEDIUM)
            .text_color(look.ink(&palette))
            .child(over.watcher())
            .when(look.washes_on_hover(), |row| row.bg(over.wash(wash)))
            .when(look.is_pressed_to_open() && !self.is_still, |row| {
                row.cursor_pointer()
                    .track_focus(&focus)
                    .tab_stop(true)
                    .no_pointer_focus()
            })
            .when_some(self.on_click, |row, act| clicked(row, &focus, act))
            .when(look == RowLook::Carried, |row| {
                row.w(px(CARRIED_WIDTH)).m_0()
            })
            .child(
                picture(self.picture)
                    .debug_selector(move || of_picture)
                    .opacity(opacity),
            )
            .child(
                label(self.title, self.note, look.note_ink(&palette))
                    .debug_selector(move || of_name)
                    .opacity(opacity),
            )
            .children(self.mark)
            .children(trailing)
            .children(self.line)
            .children(ring)
            .children(look.outline(&palette));
        look.dress(row, &palette)
            .when(self.is_dragged, |row| row.opacity(DRAGGED))
    }
}

fn picture(picture: AnyElement) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(PICTURE))
        .child(picture)
}

fn label(
    title: RowTitle,
    note: Option<SharedString>,
    note_ink: Hsla,
) -> Div {
    let note = note.map(|note| {
        div()
            .font_family(FontFamily::Mono.family())
            .font_weight(FontWeight::NORMAL)
            .text_size(px(NOTE_TEXT))
            .line_height(px(NOTE_LINE))
            .text_color(note_ink)
            .child(CutText::new(note))
    });
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(div().line_height(px(LINE)).child(title.into_element()))
        .children(note)
}

fn cluster(buttons: Vec<AnyElement>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(GAP))
        .children(buttons)
}
