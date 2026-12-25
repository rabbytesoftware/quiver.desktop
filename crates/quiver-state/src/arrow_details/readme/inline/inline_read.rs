use super::{InlinePiece, InlineStyle};

pub(super) struct InlineRead {
    pub pieces: Vec<InlinePiece>,
    pub length: usize,
}

impl InlineRead {
    pub fn of(
        text: &str,
        style: &InlineStyle,
        length: usize,
    ) -> Self {
        let piece = InlinePiece {
            text: text.to_owned(),
            style: style.clone(),
        };
        Self {
            pieces: vec![piece],
            length,
        }
    }

    pub fn plain(
        text: &str,
        style: &InlineStyle,
    ) -> Self {
        Self::of(text, style, text.len())
    }
}
