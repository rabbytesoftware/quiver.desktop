const BETWEEN_WORDS: [char; 4] = ['"', '<', '>', '`'];
const AFTER_A_WORD: [char; 13] = [
    ')', '(', ']', '}', ',', '.', ';', ':', '\'', '\\', '!', '?', '|',
];

pub(super) fn replace_each(
    text: &str,
    replaced: impl Fn(&str) -> String,
) -> String {
    text.split_inclusive(ends_a_word)
        .map(|piece| {
            let word = piece.trim_end_matches(ends_a_word);
            let bare = word.trim_end_matches(AFTER_A_WORD);
            format!("{}{}", replaced(bare), &piece[bare.len()..])
        })
        .collect()
}

fn ends_a_word(letter: char) -> bool {
    letter.is_whitespace() || BETWEEN_WORDS.contains(&letter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_stands_around_a_word_stays() {
        let marked = replace_each("get (one): \"two\\\",\n three", |word| match word {
            "" => String::new(),
            word => format!("<{word}>"),
        });
        assert_eq!(marked, "<get> <(one>): \"<two>\\\",\n <three>");
    }
}
