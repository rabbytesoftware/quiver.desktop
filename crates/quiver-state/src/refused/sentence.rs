const ENDS: [char; 4] = ['.', '!', '?', '…'];
const END: char = '.';

fn begins_with_a_plain_word(text: &str) -> bool {
    let word = text.split_whitespace().next().unwrap_or_default();
    let word = word.strip_suffix(END).unwrap_or(word);
    !word.is_empty() && word.chars().all(char::is_alphabetic)
}

fn with_a_capital(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect()
}

pub(super) fn with_its_end(text: &str) -> String {
    let mut said = text.trim().to_owned();
    if !said.is_empty() && !said.ends_with(ENDS) {
        said.push(END);
    }
    said
}

pub fn sentence(text: &str) -> String {
    let said = with_its_end(text);
    match begins_with_a_plain_word(&said) {
        true => with_a_capital(&said),
        false => said,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reason_begins_with_a_capital_and_ends_with_a_stop() {
        for (text, wanted) in [
            ("a service cannot start", "A service cannot start."),
            (" exit status 1\n", "Exit status 1."),
            ("At least 1", "At least 1."),
            ("Try again later.", "Try again later."),
            ("why?", "why?"),
            ("quiver.core did not answer", "quiver.core did not answer."),
            ("osu! stays", "osu! stays."),
            ("PORT: At least 1", "PORT: At least 1."),
            ("", ""),
        ] {
            assert_eq!(sentence(text), wanted);
        }
    }

    #[test]
    fn a_name_at_the_beginning_keeps_its_own_letters() {
        assert_eq!(with_its_end("crowbar stays"), "crowbar stays.");
        assert_eq!(sentence("unusable"), "Unusable.");
    }
}
