use std::ops::Range;

const LINE_END: char = '\n';

pub(super) fn line_at(
    text: &str,
    at: usize,
) -> Range<usize> {
    let (before, after) = text.split_at(at);
    let starts = before.rfind(LINE_END).map_or(0, |end| end + 1);
    let ends = after.find(LINE_END).unwrap_or(after.len());
    starts..at + ends
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_goes_from_one_line_end_to_the_next() {
        let text = "one\n\nthree";
        for (at, wanted) in [(0, "one"), (3, "one"), (4, ""), (5, "three"), (10, "three")] {
            assert_eq!(&text[line_at(text, at)], wanted, "{at}");
        }
    }
}
