use std::ops::Range;

use unicode_segmentation::GraphemeCursor;

pub(super) fn letter_at(
    text: &str,
    at: usize,
) -> Range<usize> {
    let at = at.min(text.len());
    let point = (0..=at).rev().find(|at| text.is_char_boundary(*at));
    let point = point.unwrap_or_default();
    let mut cursor = GraphemeCursor::new(point, text.len(), true);
    let starts = match cursor.is_boundary(text, 0) {
        Ok(true) => point,
        _ => cursor.prev_boundary(text, 0).ok().flatten().unwrap_or(0),
    };
    let mut cursor = GraphemeCursor::new(starts, text.len(), true);
    let ends = cursor.next_boundary(text, 0).ok().flatten();
    starts..ends.unwrap_or(text.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_is_whole_whatever_it_is_made_of() {
        for letter in ["a", "é", "e\u{301}", "⚠\u{fe0f}", "👨\u{200d}👩\u{200d}👧"] {
            let text = format!("x{letter}y");
            let whole = 1..1 + letter.len();
            for at in whole.clone() {
                assert_eq!(letter_at(&text, at), whole, "{letter} {at}");
            }
            assert_eq!(letter_at(&text, whole.end), whole.end..text.len());
        }
        assert_eq!(letter_at("ab", 9), 2..2);
        assert_eq!(letter_at("", 0), 0..0);
    }
}
