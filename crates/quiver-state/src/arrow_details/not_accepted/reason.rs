use super::Problem;
use crate::i18n::en::arrow_page::{failed_tries, page};
use crate::i18n::{Params, Translator};

const NEXT: &str = ", ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    ItsExtensions(Vec<String>),
    ItsParent {
        parent: String,
        problems: Vec<Problem>,
    },
}

impl Reason {
    pub fn text(
        &self,
        tr: &Translator,
    ) -> String {
        match self {
            Self::ItsExtensions(extensions) => {
                let named = Params::new().with("extensions", extensions.join(NEXT));
                tr.t_with(failed_tries::NO_LONGER_FITS, &named)
            }
            Self::ItsParent { parent, problems } => {
                let named = Params::new().with("parent", parent.as_str());
                let line = tr.t_with(failed_tries::NOT_ACCEPTED, &named);
                let problems: Vec<String> = problems.iter().map(|it| it.words(tr)).collect();
                let because = Params::new()
                    .with("line", line)
                    .with("reason", problems.join(NEXT));
                tr.t_with(page::BECAUSE, &because)
            }
        }
    }
}
