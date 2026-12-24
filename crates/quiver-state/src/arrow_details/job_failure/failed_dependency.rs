use crate::i18n::en::arrow_page::{failed_tries, page};
use crate::i18n::{Params, Translator};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailedDependency {
    pub name: String,
    pub reason: Option<String>,
}

impl FailedDependency {
    pub(super) fn text(
        &self,
        tr: &Translator,
    ) -> String {
        let named = Params::new().with("name", self.name.as_str());
        let line = tr.t_with(failed_tries::DEPENDENCY, &named);
        let Some(reason) = self.reason.as_deref() else {
            return line;
        };
        let params = Params::new().with("line", line).with("reason", reason);
        tr.t_with(page::BECAUSE, &params)
    }
}
