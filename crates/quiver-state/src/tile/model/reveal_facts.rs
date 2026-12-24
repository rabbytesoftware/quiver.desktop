use crate::i18n::Key;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RevealFacts {
    pub text: String,
    pub held_as: Option<Key>,
    pub os: Option<[bool; 3]>,
    pub stars: Option<u64>,
}

pub fn os_families(compatible: &[String]) -> [bool; 3] {
    let has = |family: &str| {
        compatible
            .iter()
            .any(|v| v.split('/').next() == Some(family))
    };
    [has("linux"), has("darwin"), has("windows")]
}
