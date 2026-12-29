use super::Problem;
use crate::i18n::en::arrow_page::{failed_tries, page};
use crate::i18n::{Params, Translator};

const NEXT: &str = ", ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reason {
    pub parent: String,
    pub problems: Vec<Problem>,
}

impl Reason {
    pub fn text(
        &self,
        tr: &Translator,
    ) -> String {
        let named = Params::new().with("parent", self.parent.as_str());
        let line = tr.t_with(failed_tries::NOT_ACCEPTED, &named);
        let problems: Vec<String> = self.problems.iter().map(|it| it.words(tr)).collect();
        let because = Params::new()
            .with("line", line)
            .with("reason", problems.join(NEXT));
        tr.t_with(page::BECAUSE, &because)
    }
}
