use std::ops::Range;
use std::rc::Rc;

use gpui::{px, Context, FocusHandle, Pixels, Point};

use crate::text::flowing::flowing_piece::FlowingPiece;

const STILL_A_CLICK: Pixels = px(4.0);

pub(super) struct MarkedSpan {
    pub focus: FocusHandle,
    pub is_held: bool,
    pieces: Rc<[FlowingPiece]>,
    pressed_at: Point<Pixels>,
    from: usize,
    to: usize,
}

impl MarkedSpan {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            is_held: false,
            pieces: Rc::default(),
            pressed_at: Point::default(),
            from: 0,
            to: 0,
        }
    }

    pub fn span(&self) -> Range<usize> {
        self.from.min(self.to)..self.from.max(self.to)
    }

    pub fn is_idle(&self) -> bool {
        !self.is_held && self.from == self.to
    }

    pub fn follow(
        &mut self,
        pieces: &Rc<[FlowingPiece]>,
    ) {
        if self.pieces == *pieces {
            return;
        }
        self.pieces = pieces.clone();
        self.clear();
    }

    pub fn has_reached(
        &self,
        at: usize,
    ) -> bool {
        self.to == at
    }

    pub fn clicked_at(
        &self,
        place: Point<Pixels>,
    ) -> Option<Point<Pixels>> {
        let way = (place - self.pressed_at).magnitude();
        (way <= f64::from(STILL_A_CLICK)).then_some(self.pressed_at)
    }

    pub fn begin(
        &mut self,
        at: usize,
        place: Point<Pixels>,
    ) {
        self.pressed_at = place;
        (self.from, self.to, self.is_held) = (at, at, true);
    }

    pub fn reach(
        &mut self,
        at: usize,
    ) {
        self.to = at;
    }

    pub fn let_go(&mut self) {
        self.is_held = false;
    }

    pub fn clear(&mut self) {
        (self.from, self.to, self.is_held) = (0, 0, false);
    }
}
