#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Piece {
    Code(usize),
    Text(usize),
    Comment(usize),
}

impl Piece {
    pub(super) fn length(self) -> usize {
        match self {
            Self::Code(length) | Self::Text(length) | Self::Comment(length) => length,
        }
    }
}
