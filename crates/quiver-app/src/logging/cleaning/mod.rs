mod addresses;
mod bare_tokens;
mod named_secrets;
mod page_content;
mod quoted_values;
mod words;

const HIDDEN: &str = "[hidden]";
const CUT: &str = " [cut]";
const LONGEST: usize = 8 * 1024;
const LINE_BREAK: &str = "\\n";

pub(super) fn clean(text: &str) -> String {
    let cleaned = [
        page_content::hide,
        quoted_values::hide,
        addresses::hide,
        named_secrets::hide,
        bare_tokens::hide,
    ]
    .iter()
    .fold(shortened(text), |text, hide| hide(&text));
    in_one_line(&cleaned)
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
        .replace('\n', LINE_BREAK)
        .replace(char::is_control, " ")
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
        ] {
            assert_eq!(clean(text), wanted);
        }
    }

    #[test]
    fn a_long_text_is_cut_between_two_letters() {
        let wanted = format!("a{}{CUT}", "é".repeat((LONGEST - 1) / 2));
        assert_eq!(clean(&format!("a{}", "é".repeat(LONGEST))), wanted);
    }
}
