use std::ops::Range;

use gpui::{px, Pixels, ShapedLine, SharedString};

pub(super) struct Fragment {
    pub span: Range<usize>,
    pub line: ShapedLine,
    pub left: Pixels,
    pub before: Pixels,
    pub after: Pixels,
    pub is_code: bool,
    pub link: Option<SharedString>,
}

impl Fragment {
    pub fn width(&self) -> Pixels {
        self.before + self.line.width + self.after
    }

    pub fn right(&self) -> Pixels {
        self.left + self.width()
    }

    pub fn x_of(
        &self,
        index: usize,
    ) -> Pixels {
        if index <= self.span.start {
            return self.left;
        }
        if index >= self.span.end {
            return self.right();
        }
        self.left + self.before + self.line.x_for_index(index - self.span.start)
    }

    pub fn index_at(
        &self,
        x: Pixels,
    ) -> usize {
        let inside = (x - self.left - self.before).max(px(0.0));
        self.span.start + self.line.closest_index_for_x(inside)
    }
}
