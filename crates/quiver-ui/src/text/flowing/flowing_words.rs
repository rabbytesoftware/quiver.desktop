use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    fill, point, px, size, App, AvailableSpace, Bounds, CursorStyle, ElementId, Entity,
    GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId, LayoutId, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Style, TextStyle, Window,
};

use crate::text::flowing::flowing_look::FlowingLook;
use crate::text::flowing::flowing_piece::FlowingPiece;
use crate::text::flowing::fragment::Fragment;
use crate::text::flowing::laid_text::LaidText;
use crate::text::flowing::marked_span::MarkedSpan;
use crate::text::flowing::prepared::Prepared;
use crate::text::flowing::shaping::Shaping;

const ROUNDING: Pixels = px(0.5);
const AROUND_CODE: Pixels = px(1.0);

pub(super) struct FlowingWords {
    pub pieces: Rc<[FlowingPiece]>,
    pub look: FlowingLook,
    pub marked: Entity<MarkedSpan>,
    pub mark_ink: Hsla,
}

fn laid(
    pieces: &[FlowingPiece],
    look: &FlowingLook,
    style: TextStyle,
    room: Option<Pixels>,
    window: &Window,
) -> LaidText {
    let shaping = Shaping {
        pieces,
        look,
        style,
        window,
    };
    LaidText::of(&shaping, room.map(|room| room + ROUNDING))
}

impl FlowingWords {
    fn paint_fragment(
        &self,
        fragment: &Fragment,
        corner: Point<Pixels>,
        baseline: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) {
        let line = &fragment.line;
        let left = corner.x + fragment.left;
        let top = corner.y + baseline - line.ascent;
        let height = line.ascent + line.descent;
        if fragment.is_code {
            let ground = Bounds {
                origin: point(left, top - AROUND_CODE),
                size: size(fragment.width(), height + AROUND_CODE * 2.0),
            };
            window.paint_quad(fill(ground, self.look.code_ground));
        }
        let start = point(left + fragment.before, top);
        if let Err(error) = line.paint(start, height, window, cx) {
            log::warn!("a line of text could not be drawn: {error}");
        }
    }

    fn paint_marked(
        &self,
        text: &LaidText,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &App,
    ) {
        let span = self.marked.read(cx).span();
        for row in 0..text.rows.len() {
            let Some((from, to)) = text.marked_in(row, &span) else {
                continue;
            };
            let corner = bounds.origin + point(from, text.top_of(row));
            let width = to.unwrap_or(bounds.size.width) - from;
            let marked = Bounds::new(corner, size(width, self.look.line_height));
            window.paint_quad(fill(marked, self.mark_ink));
        }
    }

    fn mark_from_a_press(
        &self,
        text: Rc<LaidText>,
        bounds: Bounds<Pixels>,
        whole: Hitbox,
        window: &mut Window,
    ) {
        let (view, marked) = (window.current_view(), self.marked.clone());
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if !phase.bubble() || event.button != MouseButton::Left {
                return;
            }
            if whole.is_hovered(window) {
                let place = event.position - bounds.origin;
                marked.update(cx, |marked, _| marked.begin(text.index_at(place), place));
                return cx.notify(view);
            }
            if !marked.read(cx).is_idle() {
                marked.update(cx, |marked, _| marked.clear());
                cx.notify(view);
            }
        });
    }

    fn mark_to_the_pointer(
        &self,
        text: Rc<LaidText>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
    ) {
        let (view, marked) = (window.current_view(), self.marked.clone());
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
            let is_pressed = event.pressed_button == Some(MouseButton::Left);
            if !phase.bubble() || !is_pressed || !marked.read(cx).is_held {
                return;
            }
            let at = text.index_at(event.position - bounds.origin);
            if marked.read(cx).has_reached(at) {
                return;
            }
            marked.update(cx, |marked, _| marked.reach(at));
            cx.notify(view);
        });
    }

    fn let_go_or_open(
        &self,
        text: Rc<LaidText>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
    ) {
        let (view, marked) = (window.current_view(), self.marked.clone());
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
            let is_left = event.button == MouseButton::Left;
            if !phase.bubble() || !is_left || !marked.read(cx).is_held {
                return;
            }
            marked.update(cx, |marked, _| marked.let_go());
            cx.notify(view);
            let clicked = marked.read(cx).clicked_at(event.position - bounds.origin);
            if let Some(link) = clicked.and_then(|place| text.link_at(place)) {
                marked.update(cx, |marked, _| marked.clear());
                cx.stop_propagation();
                cx.open_url(&link);
            }
        });
    }
}

impl IntoElement for FlowingWords {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for FlowingWords {
    type RequestLayoutState = TextStyle;
    type PrepaintState = Prepared;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, TextStyle) {
        let style = window.text_style();
        let (pieces, look, own) = (self.pieces.clone(), self.look.clone(), style.clone());
        let layout =
            window.request_measured_layout(Style::default(), move |known, available, window, _| {
                let offered = match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    AvailableSpace::MinContent | AvailableSpace::MaxContent => None,
                };
                let room = known.width.or(offered);
                let text = laid(&pieces, &look, own.clone(), room, window);
                size(known.width.unwrap_or(text.widest()), text.height())
            });
        (layout, style)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        style: &mut TextStyle,
        window: &mut Window,
        _: &mut App,
    ) -> Prepared {
        let room = Some(bounds.size.width);
        let text = laid(&self.pieces, &self.look, style.clone(), room, window);
        let whole = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let places = text.places_of_links().into_iter();
        let links = places
            .map(|place| window.insert_hitbox(place + bounds.origin, HitboxBehavior::Normal))
            .collect();
        Prepared {
            text: Rc::new(text),
            whole,
            links,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut TextStyle,
        prepared: &mut Prepared,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Prepared { text, whole, links } = prepared;
        for (row, fragments) in text.rows.iter().enumerate() {
            let corner = bounds.origin + point(px(0.0), text.top_of(row));
            for fragment in fragments {
                self.paint_fragment(fragment, corner, text.baseline, window, cx);
            }
        }
        self.paint_marked(text, bounds, window, cx);
        window.set_cursor_style(CursorStyle::IBeam, whole);
        for link in links {
            window.set_cursor_style(CursorStyle::PointingHand, link);
        }
        self.mark_from_a_press(text.clone(), bounds, whole.clone(), window);
        self.mark_to_the_pointer(text.clone(), bounds, window);
        self.let_go_or_open(text.clone(), bounds, window);
    }
}
