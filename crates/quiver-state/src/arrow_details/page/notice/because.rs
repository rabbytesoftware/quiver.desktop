use crate::i18n::en::arrow_page::page;
use crate::i18n::{Params, Translator};

pub(super) fn because(
    line: String,
    reason: Option<String>,
    tr: &Translator,
) -> String {
    let Some(reason) = reason.filter(|reason| !reason.is_empty()) else {
        return line;
    };
    let params = Params::new().with("line", line).with("reason", reason);
    tr.t_with(page::BECAUSE, &params)
}
