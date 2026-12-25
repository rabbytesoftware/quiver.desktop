mod code_span;
mod inline_piece;
mod inline_read;
mod inline_style;
mod reading;

pub use inline_piece::InlinePiece;
pub use inline_style::InlineStyle;

use inline_read::InlineRead;

const PICTURE: &str = "![";
const LONGEST: usize = 4096;

pub(super) fn pieces_with_code(source: &str) -> Option<Vec<InlinePiece>> {
    let source = source.trim();
    if source.contains(['\n', '\r']) || source.contains(PICTURE) || source.len() > LONGEST {
        return None;
    }
    let pieces = reading::read(source, &InlineStyle::default())?;
    let has_code = pieces.iter().any(|piece| piece.style.is_code);
    has_code.then_some(pieces)
}

#[cfg(test)]
mod tests;
