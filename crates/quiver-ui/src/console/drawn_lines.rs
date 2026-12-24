use std::cell::RefCell;
use std::rc::Rc;

use gpui::{Pixels, Point};

use crate::console::drawn_line::DrawnLine;
use crate::console::letter_around::LetterAround;
use crate::console::line_place::LinePlace;

#[derive(Clone)]
pub struct DrawnLines {
    letter_around: LetterAround,
    lines: Rc<RefCell<Vec<DrawnLine>>>,
}

impl DrawnLines {
    pub fn new(letter_around: LetterAround) -> Self {
        Self {
            letter_around,
            lines: Rc::default(),
        }
    }

    pub fn forget(&self) {
        self.lines.borrow_mut().clear();
    }

    pub(super) fn add(
        &self,
        line: DrawnLine,
    ) {
        self.lines.borrow_mut().push(line);
    }

    pub fn first(&self) -> Option<(u64, Pixels)> {
        let lines = self.lines.borrow();
        lines.first().map(|line| (line.id, line.row.top()))
    }

    pub fn letter_at(
        &self,
        at: Point<Pixels>,
    ) -> Option<LinePlace> {
        let lines = self.lines.borrow();
        let line = lines.iter().find(|line| line.row.contains(&at))?;
        let letter = line.texts.letter_at(at)?;
        Some(line.place(letter))
    }

    pub fn gap_on_a_line(
        &self,
        at: Point<Pixels>,
    ) -> Option<LinePlace> {
        let lines = self.lines.borrow();
        let line = lines.iter().find(|line| line.row.contains(&at))?;
        Some(line.place(line.texts.gap_at(at, self.letter_around)))
    }

    pub fn letter_in_the_nearest_line(
        &self,
        at: Point<Pixels>,
    ) -> Option<LinePlace> {
        let lines = self.lines.borrow();
        let line = nearest_line(&lines, at)?;
        let letter = line.texts.letter_at(at)?;
        Some(line.place(letter))
    }

    pub fn nearest_gap(
        &self,
        at: Point<Pixels>,
    ) -> Option<LinePlace> {
        let lines = self.lines.borrow();
        let line = nearest_line(&lines, at)?;
        Some(line.place(line.texts.gap_at(at, self.letter_around)))
    }
}

fn nearest_line(
    lines: &[DrawnLine],
    at: Point<Pixels>,
) -> Option<&DrawnLine> {
    let starts_above = |line: &&DrawnLine| line.row.top() <= at.y;
    lines.iter().rfind(starts_above).or(lines.first())
}
