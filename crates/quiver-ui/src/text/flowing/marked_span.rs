use std::ops::Range;
use std::rc::Rc;

use gpui::{Context, FocusHandle};

use crate::text::flowing::flowing_piece::FlowingPiece;

pub(super) struct MarkedSpan {
    pub focus: FocusHandle,
    pub is_held: bool,
    pieces: Rc<[FlowingPiece]>,
    from: usize,
    to: usize,
}

impl MarkedSpan {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            is_held: false,
            pieces: Rc::default(),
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

    pub fn begin(
        &mut self,
        at: usize,
    ) {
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
