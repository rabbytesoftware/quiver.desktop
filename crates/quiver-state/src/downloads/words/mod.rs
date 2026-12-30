mod card_facts;
mod card_words;
mod finished_words;
mod places;

pub use card_facts::CardFacts;

use super::verb_label;
use crate::domain::DownloadVerb;
use crate::i18n::Translator;

fn line(
    verb: DownloadVerb,
    version: &str,
    translator: &Translator,
) -> String {
    let verb = translator.t(verb_label(verb));
    match version {
        "" => verb,
        _ => format!("{verb} · {version}"),
    }
}
