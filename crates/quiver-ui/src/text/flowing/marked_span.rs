use std::ops::Range;

use gpui::{Context, FocusHandle};

pub(super) struct MarkedSpan {
    pub focus: FocusHandle,
    pub is_held: bool,
    from: usize,
    to: usize,
}

impl MarkedSpan {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            is_held: false,
            from: 0,
            to: 0,
        }
    }

    pub fn span(&self) -> Range<usize> {
        self.from.min(self.to)..self.from.max(self.to)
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
