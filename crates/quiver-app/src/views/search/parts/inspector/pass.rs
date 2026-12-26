use gpui::prelude::*;
use gpui::{div, App, Div};
use quiver_state::i18n::en::search as text;
use quiver_state::i18n::Translator;
use quiver_state::store::SearchState;
use quiver_theme::FontFamily;
use quiver_ui::CutText;

use super::sections::{row, rows, section};

pub(super) fn pass(
    words: &str,
    state: &SearchState,
    translator: &Translator,
    cx: &App,
) -> Div {
    let said = |key, value: String| row(translator.t(key), div().child(CutText::new(value)), cx);
    let coded = |key, value: String| {
        let value = div()
            .font_family(FontFamily::Mono.family())
            .child(CutText::new(value));
        row(translator.t(key), value, cx)
    };
    let counts = state.summary.as_ref().map_or((0, 0, 0), |summary| {
        (summary.found, summary.verified, summary.skipped)
    });
    let counts = format!("{} / {} / {}", counts.0, counts.1, counts.2);
    let job = state.job.as_ref();
    let body = rows()
        .child(said(text::INSPECTOR_QUERY, words.to_owned()))
        .children(job.map(|job| coded(text::INSPECTOR_JOB, job.id.clone())))
        .child(coded(text::INSPECTOR_COUNTS, counts))
        .children(job.map(|job| said(text::INSPECTOR_EXPIRES, job.expires_at.clone())));
    section(&translator.t(text::INSPECTOR_PASS), None, body, cx)
}
