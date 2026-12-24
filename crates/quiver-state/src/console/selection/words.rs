use std::ops::Range;

pub(super) fn word_at(
    text: &str,
    at: usize,
) -> Range<usize> {
    let Some(letter) = text.get(at..).and_then(|rest| rest.chars().next()) else {
        return at..at;
    };
    if !is_of_a_word(letter) {
        return at..at + letter.len_utf8();
    }
    let before = text[..at].trim_end_matches(is_of_a_word).len();
    let after = text[at..].trim_start_matches(is_of_a_word).len();
    before..text.len() - after
}

fn is_of_a_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_its_letters_and_a_sign_stands_alone() {
        let text = "took=1.8 días_x";
        for (at, wanted) in [
            (0, "took"),
            (3, "took"),
            (4, "="),
            (5, "1"),
            (8, " "),
            (9, "días_x"),
            (text.len() - 1, "días_x"),
            (text.len(), ""),
        ] {
            assert_eq!(&text[word_at(text, at)], wanted, "{at}");
        }
    }
}
