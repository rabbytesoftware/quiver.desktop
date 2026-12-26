mod addresses;
mod bare_tokens;
mod named_secrets;
mod own_name;
mod page_content;
mod quoted;
mod quoted_values;
mod secret_name;
mod secret_value;
mod words;

const HIDDEN: &str = "[hidden]";
const CUT: &str = " [cut]";
const LONGEST: usize = 8 * 1024;
const LINE_BREAK: &str = "\\n";
const LINE_BREAKS: [char; 3] = ['\n', '\u{2028}', '\u{2029}'];

pub(super) fn clean(text: &str) -> String {
    let cleaned = [
        page_content::hide,
        quoted_values::hide,
        addresses::hide,
        named_secrets::hide,
        bare_tokens::hide,
    ]
    .iter()
    .fold(text.to_owned(), |text, hide| hide(&text));
    shortened(&in_one_line(&cleaned))
}

fn shortened(text: &str) -> String {
    if text.len() <= LONGEST {
        return text.to_owned();
    }
    let mut end = LONGEST;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{CUT}", &text[..end])
}

fn in_one_line(text: &str) -> String {
    text.trim_end()
        .replace("\r\n", LINE_BREAK)
        .replace(LINE_BREAKS, LINE_BREAK)
        .replace(is_unseen, " ")
}

fn is_unseen(letter: char) -> bool {
    letter.is_control() || turns_the_text(letter)
}

fn turns_the_text(letter: char) -> bool {
    matches!(
        letter,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_that_was_secret_is_left_of_a_line() {
        for (text, wanted) in [
            (
                "the library of local could not be saved: disk full",
                "the library of local could not be saved: disk full",
            ),
            (
                "error sending request for url (https://me:pw@host:80/v0/x?token=abc): refused",
                "error sending request for url (https://[hidden]@host:80/v0/x?[hidden]): refused",
            ),
            (
                r#"level=WARN msg="fetch" url="https://u:p@h/x?y=z" token=abc ns=quiver.chat"#,
                r#"level=WARN msg="fetch" url="https://[hidden]@h/x?[hidden]" token=[hidden] ns=quiver.chat"#,
            ),
            (
                r#"{"err":"Get \"https://u:p@h/x?y=z\": dial tcp","password":"a b"}"#,
                r#"{"err":"Get \"https://[hidden]@h/x?[hidden]\": dial tcp","password":"[hidden]"}"#,
            ),
            (
                "settings: invalid type: string \"token=x https://a\", expected u16 at line 1",
                "settings: invalid type: string [hidden], expected u16 at line 1",
            ),
            (
                "Authorization: Bearer abc\nHost: here",
                "Authorization: [hidden]\\nHost: here",
            ),
            ("one\r\ntwo\tthree\u{1b}[31m\n", "one\\ntwo three [31m"),
            ("one\u{2028}two\u{2029}three", "one\\ntwo\\nthree"),
            ("one\u{202E}two\u{2066}three\u{200F}", "one two three "),
            (
                r#"AddSubmission { url: "https://me:pw@host", code: "123456" }"#,
                r#"AddSubmission { url: "https://[hidden]@host", code: "[hidden]" }"#,
            ),
        ] {
            assert_eq!(clean(text), wanted);
        }
    }

    #[test]
    fn a_long_text_is_cut_between_two_letters() {
        let wanted = format!("a{}{CUT}", "é".repeat((LONGEST - 1) / 2));
        assert_eq!(clean(&format!("a{}", "é".repeat(LONGEST))), wanted);
    }

    #[test]
    fn a_text_is_cleaned_before_it_is_cut() {
        let told = clean(&format!("https://me:{}@host", "p".repeat(LONGEST)));
        assert_eq!(told, "https://[hidden]@host");
    }
}
