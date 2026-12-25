mod delimiter_run;
mod inline_piece;
mod inline_read;
mod inline_style;
mod links;
mod reading;
mod skipping;

pub use inline_piece::InlinePiece;
pub use inline_style::InlineStyle;

use inline_read::InlineRead;

const NOT_READ_HERE: [&str; 3] = ["![", "www.", "\n"];
const LONGEST: usize = 4096;

pub(super) fn pieces_with_code(source: &str) -> Option<Vec<InlinePiece>> {
    let source = source.trim_start();
    let is_read_elsewhere = NOT_READ_HERE.iter().any(|mark| source.contains(mark));
    if !source.contains('`') || is_read_elsewhere || source.len() > LONGEST {
        return None;
    }
    if reading::has_mixed_marks(source) {
        return None;
    }
    let pieces = reading::read(source, &InlineStyle::default())?;
    let has_code = pieces.iter().any(|piece| piece.style.is_code);
    has_code.then_some(pieces)
}

#[cfg(test)]
mod tests;
