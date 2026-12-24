use gpui::{point, px, Pixels, Point, TextLayout};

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
    ) -> (usize, usize) {
        let piece = self.piece_at(at);
        let letter = self.text_of(piece).map_or(0, |text| letter_at(text, at));
        (piece, self.of_the_whole(piece, letter, at))
    }

    pub(super) fn gap_at(
        &self,
        at: Point<Pixels>,
    ) -> (usize, usize) {
        let piece = self.piece_at(at);
        let letter = match self.text_of(piece) {
            Some(text) => gap_at(text, at),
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

fn letter_at(
    text: &TextLayout,
    at: Point<Pixels>,
) -> usize {
    text.index_for_position(within(text, at))
        .unwrap_or_else(|nearest| nearest)
}

fn gap_at(
    text: &TextLayout,
    at: Point<Pixels>,
) -> usize {
    let letter = letter_at(text, at);
    let words = text.text();
    let Some(width) = words.get(letter..).and_then(|rest| rest.chars().next()) else {
        return letter;
    };
    let next = letter + width.len_utf8();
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
