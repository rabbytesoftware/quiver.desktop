use gpui::{Bounds, Pixels};

use crate::console::line_place::LinePlace;
use crate::console::line_texts::LineTexts;

pub(super) struct DrawnLine {
    pub id: u64,
    pub row: Bounds<Pixels>,
    pub texts: LineTexts,
}

impl DrawnLine {
    pub(super) fn place(
        &self,
        (piece, letter): (usize, usize),
    ) -> LinePlace {
        LinePlace {
            line: self.id,
            piece,
            letter,
        }
    }
}
