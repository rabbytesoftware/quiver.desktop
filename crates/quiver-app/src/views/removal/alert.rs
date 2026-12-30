use quiver_state::extensions::RemovalQuestion;
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::i18n::{Params, Translator};
use quiver_ui::{AlertRequest, AlertRole};

use super::words::Words;

pub(super) fn alert(
    question: &RemovalQuestion,
    tr: &Translator,
) -> AlertRequest {
    let words = Words::of(question.removal);
    let arrow = Params::new().with("name", question.arrow.as_str());
    AlertRequest {
        title: tr.t_with(words.title, &arrow).into(),
        message: words
            .deletes
            .map(|line| tr.t(line))
            .unwrap_or_default()
            .into(),
        cancel: tr.t(keys::CANCEL).into(),
        go: tr.t(words.confirm).into(),
        role: AlertRole::Destructive,
    }
}
