use super::CoreOption;
use crate::i18n::Key;

#[derive(Debug)]
pub struct CoreSection {
    pub title: Key,
    pub options: &'static [CoreOption],
}
