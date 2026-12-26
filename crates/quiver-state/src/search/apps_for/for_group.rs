use super::{AppFor, APPS_SHOWN};
use crate::i18n::{en::search as text, Translator};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ForGroup {
    pub apps: Vec<AppFor>,
    pub total: usize,
}

impl ForGroup {
    pub fn placeholder(
        &self,
        translator: &Translator,
    ) -> String {
        if self.total <= APPS_SHOWN {
            return translator.t(text::FOR_PLACEHOLDER);
        }
        translator.t_count(text::FOR_PLACEHOLDER_COUNT, self.total)
    }
}
