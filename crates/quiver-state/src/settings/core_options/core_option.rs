use super::OptionKind;
use crate::i18n::Key;

#[derive(Debug)]
pub struct CoreOption {
    pub id: &'static str,
    pub path: &'static [&'static str],
    pub label: Key,
    pub description: Key,
    pub kind: OptionKind,
}

impl CoreOption {
    pub fn key(&self) -> String {
        self.path.join(".")
    }
}
