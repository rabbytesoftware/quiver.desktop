mod inline_piece;
mod inline_reader;
mod inline_style;

pub use inline_piece::InlinePiece;
pub use inline_style::InlineStyle;

use inline_reader::InlineReader;

const NOT_READ_HERE: [&str; 3] = ["![", "www.", "\n"];

pub(super) fn pieces_with_code(source: &str) -> Option<Vec<InlinePiece>> {
    let is_read_elsewhere = NOT_READ_HERE.iter().any(|mark| source.contains(mark));
    if !source.contains('`') || is_read_elsewhere {
        return None;
    }
    let mut reader = InlineReader::default();
    reader.read(source, &InlineStyle::default())?;
    let pieces = reader.finish();
    let has_code = pieces.iter().any(|piece| piece.style.is_code);
    has_code.then_some(pieces)
}

#[cfg(test)]
mod tests;
