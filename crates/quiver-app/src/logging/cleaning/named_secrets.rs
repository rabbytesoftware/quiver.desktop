use super::secret_name::SecretName;
use super::{secret_value, HIDDEN};

pub(super) fn hide(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(is_of_a_word) {
        let end = end_of_the_word(rest, start);
        let after = &rest[end..];
        let value = SecretName::of(&rest[start..end])
            .and_then(|name| secret_value::after(name, after))
            .unwrap_or(0..0);
        kept.push_str(&rest[..end + value.start]);
        if !value.is_empty() {
            kept.push_str(HIDDEN);
        }
        rest = &after[value.end..];
    }
    kept + rest
}

fn end_of_the_word(
    text: &str,
    start: usize,
) -> usize {
    let word = &text[start..];
    start
        + word
            .find(|letter| !is_of_a_word(letter))
            .unwrap_or(word.len())
}

pub(super) fn is_of_a_word(letter: char) -> bool {
    letter.is_alphanumeric() || matches!(letter, '_' | '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_secret_name_is_set_to_is_hidden() {
        for (text, wanted) in [
            ("token=abc ns=x", "token=[hidden] ns=x"),
            ("JUPYTER_TOKEN=abc", "JUPYTER_TOKEN=[hidden]"),
            ("api-key: abc, port: 80", "api-key: [hidden], port: 80"),
            ("DB_PASS=abc;PORT=80", "DB_PASS=[hidden];PORT=80"),
            ("password=a;b n=1", "password=[hidden] n=1"),
            ("password=a,b&c n=1", "password=[hidden] n=1"),
            ("password: two words", "password: [hidden]"),
            ("password=a b64==", "password=[hidden]"),
            ("password=a\"b", "password=[hidden]\"b"),
            ("auth=abc", "auth=[hidden]"),
            ("key=abc", "key=[hidden]"),
            ("session: abc", "session: [hidden]"),
            ("password=[hidden]@host n=1", "password=[hidden] n=1"),
            (
                r#"password="a b" port=80"#,
                r#"password="[hidden]" port=80"#,
            ),
            ("password='a b' port=80", "password='[hidden]' port=80"),
            (r#"{"token":12,"n":1}"#, r#"{"token":[hidden],"n":1}"#),
            (r#"{"token":"a\"b","n":1}"#, r#"{"token":"[hidden]","n":1}"#),
            (
                r#"{"n":1,"tokens":["a","b"]}"#,
                r#"{"n":1,"tokens":[hidden]"#,
            ),
            (
                r#"{"err":"{\"token\":\"a b\",\"n\":1}"}"#,
                r#"{"err":"{\"token\":\"[hidden]\",\"n\":1}"}"#,
            ),
            ("Cookie: a=b; c=d\nHost: x", "Cookie: [hidden]\nHost: x"),
            ("token=[hidden]", "token=[hidden]"),
            ("port: 80, name=game", "port: 80, name=game"),
            ("token=", "token="),
        ] {
            assert_eq!(hide(text), wanted);
        }
    }

    #[test]
    fn white_space_before_a_value_is_no_way_around() {
        for (text, wanted) in [
            ("token:\tabc", "token:\t[hidden]"),
            ("token:\n  abc\nport: 80", "token:\n  [hidden]\nport: 80"),
            ("token=\r\nabc", "token=\r\n[hidden]"),
            ("token:\nport: 80", "token:\nport: 80"),
        ] {
            assert_eq!(hide(text), wanted);
        }
    }

    #[test]
    fn a_value_that_is_wrapped_is_hidden_inside_or_to_the_end() {
        for (text, wanted) in [
            (r#"token: Some("abc")"#, r#"token: Some("[hidden]")"#),
            (
                r#"token: Some(Token("abc")) n=1"#,
                r#"token: Some(Token("[hidden]")) n=1"#,
            ),
            (
                r#"token: String("abc"), n: 1"#,
                r#"token: String("[hidden]"), n: 1"#,
            ),
            (r#"token: Pair("a", "b")"#, r#"token: Pair([hidden]"#),
            ("token: Token(abc)\nn=1", "token: Token([hidden]\nn=1"),
            ("secret: Kept { inner: 7, more: 8 }", "secret: [hidden]"),
        ] {
            assert_eq!(hide(text), wanted);
        }
    }

    #[test]
    fn a_pairing_code_is_hidden_in_every_form_it_has() {
        for (text, wanted) in [
            (r#"{"code":"123456"}"#, r#"{"code":"[hidden]"}"#),
            (r#"code: "123456""#, r#"code: "[hidden]""#),
            ("code: Some(\"123456\")", "code: Some(\"[hidden]\")"),
            ("pairing code: 123456", "pairing code: [hidden]"),
            ("pairing code 123456.", "pairing code [hidden]."),
            (
                "PairingCode { slots: [Some('1'), Some('2')] }",
                "PairingCode { slots: [hidden]",
            ),
            ("exit code: 1", "exit code: 1"),
            (r#"code: "not_found""#, r#"code: "not_found""#),
            ("code: 3221225477", "code: 3221225477"),
        ] {
            assert_eq!(hide(text), wanted);
        }
    }

    #[test]
    fn a_secret_that_follows_its_name_without_a_sign_is_hidden() {
        for (text, wanted) in [
            ("token x", "token [hidden]"),
            ("--token x --port 80", "--token [hidden] --port 80"),
            ("--key is", "--key [hidden]"),
            (r#"("token", "x")"#, r#"("token", "[hidden]")"#),
            (r#"password "a b" n"#, r#"password "[hidden]" n"#),
            ("the token was refused: 401", "the token was refused: 401"),
            ("a bearer token is needed", "a bearer token is needed"),
            (
                "secret store: the keychain is locked",
                "secret store: the keychain is locked",
            ),
            (
                "no saved token for connection home",
                "no saved token for connection home",
            ),
            ("no answer for token\nabc", "no answer for token\nabc"),
        ] {
            assert_eq!(hide(text), wanted);
        }
    }
}
