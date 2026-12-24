use gpui::prelude::*;
use gpui::{div, px, App, Div, FontWeight, IntoElement};
use quiver_state::consent::{ConsentGroup, ConsentPort};
use quiver_state::i18n::Translator;
use quiver_theme::Palette;
use quiver_ui::ActiveQuiver;

const TEXT_SIZE: f32 = 13.;
const GROUP_GAP: f32 = 16.;
const LINE_GAP: f32 = 6.;

fn port_row(
    port: &ConsentPort,
    palette: &Palette,
) -> Div {
    let protocol = port.protocol.map(|protocol| protocol.name());
    div()
        .flex()
        .justify_between()
        .child(port.name.clone())
        .child(
            div()
                .text_color(palette.muted_foreground)
                .children(protocol),
        )
}

fn group(
    shown: &ConsentGroup,
    tr: &Translator,
    palette: &Palette,
) -> Div {
    let service = shown.service.clone().map(|name| {
        div()
            .text_color(palette.muted_foreground)
            .child(name)
    });
    div()
        .flex()
        .flex_col()
        .gap(px(LINE_GAP))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .child(shown.heading(tr)),
        )
        .children(service)
        .children(shown.ports.iter().map(|port| port_row(port, palette)))
}

pub(super) fn permission_list(
    groups: &[ConsentGroup],
    tr: &Translator,
    cx: &App,
) -> impl IntoElement {
    let palette = cx.quiver().palette;
    div()
        .flex()
        .flex_col()
        .gap(px(GROUP_GAP))
        .text_size(px(TEXT_SIZE))
        .children(groups.iter().map(|shown| group(shown, tr, &palette)))
}
