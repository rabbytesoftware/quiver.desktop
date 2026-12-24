use std::ops::Range;

use gpui::{point, px, Pixels, Point, TextLayout};

use crate::console::console_line::GAP;
use crate::console::letter_around::LetterAround;

const LAST_ROW: f32 = 1.0;
const TIME: usize = 0;
const LEVEL: usize = 1;
const SOURCE: usize = 2;
const MESSAGE: usize = 3;

pub(super) struct LineTexts {
    pub cells: [usize; MESSAGE],
    pub time: TextLayout,
    pub source: TextLayout,
    pub message: Vec<TextLayout>,
}

impl LineTexts {
    pub(super) fn letter_at(
        &self,
        at: Point<Pixels>,
    ) -> Option<(usize, usize)> {
        let piece = self.piece_at(at);
        let letter = match self.text_of(piece) {
            Some(text) => letter_under(text, at),
            None => self.is_on_the_level(at).then_some(0),
        };
        letter.map(|letter| (piece, letter))
    }

    pub(super) fn gap_at(
        &self,
        at: Point<Pixels>,
        letter_around: LetterAround,
    ) -> (usize, usize) {
        let piece = self.piece_at(at);
        let letter = match self.text_of(piece) {
            Some(text) => gap_at(text, at, letter_around),
            None => self.side_of_the_level(at),
        };
        (piece, self.of_the_whole(piece, letter, at))
    }

    fn of_the_whole(
        &self,
        piece: usize,
        letter: usize,
        at: Point<Pixels>,
    ) -> usize {
        let is_at_the_end_of_what_is_seen = self
            .text_of(piece)
            .is_some_and(|text| at.x >= text.bounds().right() || letter >= text.len());
        match self.cells.get(piece) {
            Some(whole) if is_at_the_end_of_what_is_seen => *whole,
            _ => letter,
        }
    }

    fn piece_at(
        &self,
        at: Point<Pixels>,
    ) -> usize {
        let starts_above = |text: &TextLayout| text.bounds().top() <= at.y;
        let line = self.message.iter().rposition(starts_above).unwrap_or(0);
        let message = self.message[line].bounds();
        let first_row_ends = message.top() + self.message[line].line_height();
        let is_beside_the_message = at.x < message.left() && at.y < first_row_ends;
        if line > 0 || !is_beside_the_message {
            return MESSAGE + line;
        }
        if at.x >= self.source.bounds().left() {
            return SOURCE;
        }
        match at.x < self.time.bounds().right() {
            true => TIME,
            false => LEVEL,
        }
    }

    fn text_of(
        &self,
        piece: usize,
    ) -> Option<&TextLayout> {
        match piece {
            TIME => Some(&self.time),
            LEVEL => None,
            SOURCE => Some(&self.source),
            _ => self.message.get(piece - MESSAGE),
        }
    }

    fn is_on_the_level(
        &self,
        at: Point<Pixels>,
    ) -> bool {
        let starts = self.time.bounds().right() + px(GAP);
        let ends = self.source.bounds().left() - px(GAP);
        self.cells[LEVEL] > 0 && (starts..ends).contains(&at.x)
    }

    fn side_of_the_level(
        &self,
        at: Point<Pixels>,
    ) -> usize {
        let (from, to) = (self.time.bounds().right(), self.source.bounds().left());
        match at.x < (from + to) / 2.0 {
            true => 0,
            false => self.cells[LEVEL],
        }
    }
}

fn within(
    text: &TextLayout,
    at: Point<Pixels>,
) -> Point<Pixels> {
    let bounds = text.bounds();
    let last_row = (bounds.bottom() - px(LAST_ROW)).max(bounds.top());
    point(at.x.max(bounds.left()), at.y.clamp(bounds.top(), last_row))
}

fn letter_under(
    text: &TextLayout,
    at: Point<Pixels>,
) -> Option<usize> {
    let bounds = text.bounds();
    if !(bounds.left()..bounds.right()).contains(&at.x) {
        return None;
    }
    text.index_for_position(within(text, at)).ok()
}

fn gap_at(
    text: &TextLayout,
    at: Point<Pixels>,
    letter_around: LetterAround,
) -> usize {
    let nearest = text.index_for_position(within(text, at));
    let nearest = nearest.unwrap_or_else(|nearest| nearest);
    let Range {
        start: letter,
        end: next,
    } = letter_around(&text.text(), nearest);
    let (Some(starts), Some(ends)) = (
        text.position_for_index(letter),
        text.position_for_index(next),
    ) else {
        return letter;
    };
    let is_nearer_to_the_next = starts.y == ends.y && at.x > (starts.x + ends.x) / 2.0;
    match is_nearer_to_the_next {
        true => next,
        false => letter,
    }
}

#[cfg(test)]
mod tests {
    use gpui::prelude::*;
    use gpui::{div, Context, StyledText, TestAppContext, Window};

    use super::*;

    const TEXT: &str = "abcx";
    const JUST_BESIDE: f32 = 0.5;

    struct Host {
        text: TextLayout,
    }

    impl Render for Host {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let text = StyledText::new(TEXT);
            self.text = text.layout().clone();
            div().child(text)
        }
    }

    fn three_signs(
        text: &str,
        at: usize,
    ) -> Range<usize> {
        match at < 3 {
            true => 0..3,
            false => 3..text.len(),
        }
    }

    #[gpui::test]
    fn the_pointer_changes_sides_in_the_middle_of_a_whole_letter(cx: &mut TestAppContext) {
        let (host, cx) = cx.add_window_view(|_, _| Host {
            text: TextLayout::default(),
        });
        let text = host.read_with(cx, |host, _| host.text.clone());
        let (starts, ends) = (text.position_for_index(0), text.position_for_index(3));
        let middle = (starts.unwrap().x + ends.unwrap().x) / 2.0;
        let seen = [-JUST_BESIDE, JUST_BESIDE].map(|beside| {
            let at = point(middle + px(beside), text.bounds().top());
            gap_at(&text, at, three_signs)
        });
        assert_eq!(seen, [0, 3]);
    }
}
