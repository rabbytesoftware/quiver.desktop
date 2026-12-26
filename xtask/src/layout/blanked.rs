use super::piece::Piece;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Blanked {
    pub code: String,
    pub comments: Vec<usize>,
}

impl Blanked {
    pub(super) fn of(
        source: &str,
        next_piece: fn(Option<char>, &str) -> Piece,
    ) -> Self {
        let mut read = Self::default();
        let mut at = 0;
        while at < source.len() {
            let piece = next_piece(source[..at].chars().next_back(), &source[at..]);
            let end = at + piece.length();
            read.take(piece, &source[at..end]);
            at = end;
        }
        read
    }

    fn take(
        &mut self,
        piece: Piece,
        written: &str,
    ) {
        match piece {
            Piece::Code(_) => return self.code.push_str(written),
            Piece::Comment(_) => self.comments.push(self.code.matches('\n').count() + 1),
            Piece::Text(_) => {}
        }
        let blank = |letter| if letter == '\n' { '\n' } else { ' ' };
        self.code.extend(written.chars().map(blank));
    }
}
