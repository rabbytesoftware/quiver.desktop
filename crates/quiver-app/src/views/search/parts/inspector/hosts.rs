use gpui::prelude::*;
use gpui::{div, px, App, Div};
use quiver_state::domain::{DiscoveryProvider, DiscoverySummary};
use quiver_state::i18n::en::search as text;
use quiver_state::i18n::{Params, Translator};
use quiver_ui::ActiveQuiver;

use super::sections::{apart, rows, section};

const DOT: f32 = 8.0;
const DOT_LINE_OPACITY: f32 = 0.4;

pub(super) fn hosts(
    summary: Option<&DiscoverySummary>,
    translator: &Translator,
    cx: &App,
) -> Div {
    let title = translator.t(text::INSPECTOR_HOSTS);
    let Some(summary) = summary else {
        let waiting = div()
            .text_color(cx.quiver().palette.muted_foreground)
            .child(translator.t(text::INSPECTOR_RUNNING));
        return section(&title, None, waiting, cx);
    };
    let providers = summary.providers.iter();
    let asked = translator.t_count(text::INSPECTOR_ASKED, summary.providers.len());
    let body = rows().children(providers.map(|provider| host(provider, translator, cx)));
    section(&title, Some(asked), body, cx)
}

fn host(
    provider: &DiscoveryProvider,
    translator: &Translator,
    cx: &App,
) -> Div {
    let palette = cx.quiver().palette;
    let dot = div().size(px(DOT)).flex_none().rounded_full();
    let dot = match provider.ok {
        true => dot.bg(palette.foreground),
        false => dot
            .border_1()
            .border_color(palette.foreground.opacity(DOT_LINE_OPACITY)),
    };
    let name = div()
        .flex()
        .items_center()
        .gap(px(DOT))
        .child(dot)
        .child(provider.host.clone());
    let said = div()
        .text_color(palette.muted_foreground)
        .child(answer(provider, translator));
    apart().child(name).child(said)
}

fn answer(
    provider: &DiscoveryProvider,
    translator: &Translator,
) -> String {
    if provider.ok {
        return translator.t_count(text::RESULTS_COUNT, provider.returned as usize);
    }
    let retry = provider.retry_after.map(|seconds| {
        let seconds = Params::new().with("seconds", seconds);
        translator.t_with(text::RESULTS_RETRY, &seconds)
    });
    let said = provider.reason.clone().into_iter().chain(retry);
    said.collect::<Vec<_>>().join(" · ")
}
