const HEADERS: [&str; 2] = ["authorization", "cookie"];
const PARTS_OF_A_NAME: [&str; 11] = [
    "token",
    "secret",
    "password",
    "passwd",
    "passphrase",
    "pwd",
    "apikey",
    "privatekey",
    "accesskey",
    "pairingcode",
    "credential",
];
const WHOLE_NAMES: [&str; 5] = ["auth", "bearer", "key", "session", "slots"];
const END_OF_A_NAME: &str = "pass";
const CODE: &str = "code";
const FLAG: &str = "--";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SecretName {
    Header,
    Secret,
    Flag,
    Setting,
    Code,
}

impl SecretName {
    pub fn of(word: &str) -> Option<Self> {
        let name = word.replace(['_', '-'], "").to_ascii_lowercase();
        let is_secret =
            name.ends_with(END_OF_A_NAME) || PARTS_OF_A_NAME.iter().any(|part| name.contains(part));
        let is_setting = WHOLE_NAMES.contains(&name.as_str());
        match name {
            _ if HEADERS.iter().any(|header| name.contains(header)) => Some(Self::Header),
            _ if word.starts_with(FLAG) && (is_secret || is_setting) => Some(Self::Flag),
            _ if is_secret => Some(Self::Secret),
            _ if is_setting => Some(Self::Setting),
            _ if name.ends_with(CODE) => Some(Self::Code),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_that_names_a_secret_is_known() {
        for (word, wanted) in [
            ("Set-Cookie", Some(SecretName::Header)),
            ("Proxy-Authorization", Some(SecretName::Header)),
            ("JUPYTER_TOKEN", Some(SecretName::Secret)),
            ("api-key", Some(SecretName::Secret)),
            ("DB_PASS", Some(SecretName::Secret)),
            ("--token", Some(SecretName::Flag)),
            ("--key", Some(SecretName::Flag)),
            ("session", Some(SecretName::Setting)),
            ("PairingCode", Some(SecretName::Secret)),
            ("code", Some(SecretName::Code)),
            ("--port", None),
            ("keychain", None),
            ("passed", None),
        ] {
            assert_eq!(SecretName::of(word), wanted, "{word}");
        }
    }
}
