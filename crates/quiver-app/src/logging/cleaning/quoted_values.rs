use super::HIDDEN;

const QUOTES: [char; 2] = ['"', '`'];

struct Quoting {
    before: &'static str,
    after: &'static [&'static str],
}

const OF_A_VALUE: [Quoting; 5] = [
    Quoting {
        before: "invalid type: ",
        after: &[", expected"],
    },
    Quoting {
        before: "invalid value: ",
        after: &[", expected"],
    },
    Quoting {
        before: "unknown variant ",
        after: &[", expected", ", there are no"],
    },
    Quoting {
        before: "unknown field ",
        after: &[", expected", ", there are no"],
    },
    Quoting {
        before: "parsing ",
        after: &[": invalid syntax", ": value out of range"],
    },
];

pub(super) fn hide(text: &str) -> String {
    OF_A_VALUE
        .iter()
        .fold(text.to_owned(), |text, quoting| quoting.hide(&text))
}

impl Quoting {
    fn hide(
        &self,
        text: &str,
    ) -> String {
        let mut kept = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(at) = rest.find(self.before) {
            let (before, quoting) = rest.split_at(at + self.before.len());
            kept.push_str(before);
            rest = quoting;
            if let Some(kind) = kind_of_the_value(quoting) {
                kept.push_str(kind.trim_end_matches('\\'));
                kept.push_str(HIDDEN);
                rest = &quoting[self.end_of_the_value(quoting)..];
            }
        }
        kept + rest
    }

    fn end_of_the_value(
        &self,
        quoting: &str,
    ) -> usize {
        self.after
            .iter()
            .filter_map(|after| quoting.rfind(after))
            .max()
            .unwrap_or(quoting.len())
    }
}

fn kind_of_the_value(quoting: &str) -> Option<&str> {
    let kind = &quoting[..quoting.find(QUOTES)?];
    kind.chars().all(is_of_a_kind).then_some(kind)
}

fn is_of_a_kind(letter: char) -> bool {
    letter.is_alphabetic() || matches!(letter, ' ' | '\\')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_about_a_value_does_not_repeat_it() {
        for (text, wanted) in [
            (
                "invalid type: string \"a \\\"b\\\", expected\", expected u16 at line 1 column 5",
                "invalid type: string [hidden], expected u16 at line 1 column 5",
            ),
            (
                "invalid value: integer `25565`, expected a port",
                "invalid value: integer [hidden], expected a port",
            ),
            (
                "unknown variant `me`, expected one of `a`, `b`",
                "unknown variant [hidden], expected one of `a`, `b`",
            ),
            (
                "unknown variant `me`, there are no variants",
                "unknown variant [hidden], there are no variants",
            ),
            ("unknown field `me`", "unknown field [hidden]"),
            (
                r#"strconv.Atoi: parsing "me": invalid syntax"#,
                "strconv.Atoi: parsing [hidden]: invalid syntax",
            ),
            (
                r#"{"err":"parsing \"me\": invalid syntax"}"#,
                r#"{"err":"parsing [hidden]: invalid syntax"}"#,
            ),
            (
                "invalid type: null, expected a string at line 1 column 4",
                "invalid type: null, expected a string at line 1 column 4",
            ),
            (
                r#"parsing the answer: "x" is missing"#,
                r#"parsing the answer: "x" is missing"#,
            ),
            (
                "invalid type: null, expected a list; invalid type: string \"me\", expected u8",
                "invalid type: null, expected a list; invalid type: string [hidden], expected u8",
            ),
            (
                r#"parsing "me": invalid syntax, parsing "you""#,
                "parsing [hidden]: invalid syntax, parsing [hidden]",
            ),
            ("missing field `name`", "missing field `name`"),
        ] {
            assert_eq!(hide(text), wanted);
        }
    }

    #[test]
    fn the_messages_of_serde_are_the_ones_it_knows() {
        #[derive(Debug, serde::Deserialize)]
        enum Kind {
            Known,
        }
        let told = |err: serde_json::Error| hide(&err.to_string());
        assert!(matches!(
            serde_json::from_str::<Kind>("\"Known\""),
            Ok(Kind::Known)
        ));
        assert_eq!(
            told(serde_json::from_str::<Kind>("\"hunter2\"").unwrap_err()),
            "unknown variant [hidden], expected `Known` at line 1 column 9"
        );
        assert_eq!(
            told(serde_json::from_str::<u8>("\"hunter2\"").unwrap_err()),
            "invalid type: string [hidden], expected u8 at line 1 column 9"
        );
        assert_eq!(
            told(serde_json::from_str::<u8>("25565").unwrap_err()),
            "invalid value: integer [hidden], expected u8 at line 1 column 5"
        );
    }
}
