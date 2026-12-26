use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

use super::letters::letter_at;

pub(super) fn word_at(
    text: &str,
    at: usize,
) -> Range<usize> {
    let letter = letter_at(text, at);
    let written = &text[letter.clone()];
    if written.trim().is_empty() {
        return letter.start..letter.start;
    }
    if !is_of_a_word(written) {
        return letter;
    }
    let before = text[..letter.start].graphemes(true).rev();
    let after = text[letter.end..].graphemes(true);
    let starts = letter.start - length_of_the_word(before);
    starts..letter.end + length_of_the_word(after)
}

fn length_of_the_word<'a>(letters: impl Iterator<Item = &'a str>) -> usize {
    letters
        .take_while(|letter| is_of_a_word(letter))
        .map(str::len)
        .sum()
}

fn is_of_a_word(letter: &str) -> bool {
    letter.starts_with(|sign: char| sign.is_alphanumeric() || sign == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_its_letters_a_sign_stands_alone_and_a_blank_is_nothing() {
        let text = "took=1.8 días_x";
        for (at, wanted) in [
            (0, "took"),
            (3, "took"),
            (4, "="),
            (5, "1"),
            (8, ""),
            (9, "días_x"),
            (text.len() - 1, "días_x"),
            (text.len(), ""),
        ] {
            assert_eq!(&text[word_at(text, at)], wanted, "{at}");
        }
    }

    #[test]
    fn a_word_keeps_letters_made_of_several_signs() {
        let text = "a cafe\u{301}s ⚠\u{fe0f} 👨\u{200d}👩\u{200d}👧";
        for (sign, wanted) in [
            ('c', "cafe\u{301}s"),
            ('\u{301}', "cafe\u{301}s"),
            ('\u{fe0f}', "⚠\u{fe0f}"),
            ('👩', "👨\u{200d}👩\u{200d}👧"),
        ] {
            let at = text.find(sign).unwrap();
            assert_eq!(&text[word_at(text, at)], wanted, "{sign}");
        }
    }
}
