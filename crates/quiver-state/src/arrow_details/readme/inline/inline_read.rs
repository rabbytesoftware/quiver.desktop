use super::InlinePiece;

pub(super) struct InlineRead {
    pub pieces: Vec<InlinePiece>,
    pub length: usize,
}
