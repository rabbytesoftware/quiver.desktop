use std::cell::RefCell;
use std::rc::Rc;

use gpui::{Pixels, Point};

use crate::console::drawn_line::DrawnLine;
use crate::console::line_place::LinePlace;

#[derive(Clone, Default)]
pub struct DrawnLines {
    lines: Rc<RefCell<Vec<DrawnLine>>>,
}

impl DrawnLines {
    pub fn forget(&self) {
        self.lines.borrow_mut().clear();
    }

    pub(super) fn add(
        &self,
        line: DrawnLine,
    ) {
        self.lines.borrow_mut().push(line);
    }

    pub fn letter_at(
        &self,
        at: Point<Pixels>,
    ) -> Option<LinePlace> {
        self.of_the_line_at(at, |line| line.place(line.texts.letter_at(at)))
    }

    pub fn gap_at(
        &self,
        at: Point<Pixels>,
    ) -> Option<LinePlace> {
        self.of_the_line_at(at, |line| line.place(line.texts.gap_at(at)))
    }

    fn of_the_line_at(
        &self,
        at: Point<Pixels>,
        place: impl Fn(&DrawnLine) -> LinePlace,
    ) -> Option<LinePlace> {
        let lines = self.lines.borrow();
        let starts_above = |line: &&DrawnLine| line.row.top() <= at.y;
        let line = lines.iter().rfind(starts_above).or(lines.first())?;
        Some(place(line))
    }
}
