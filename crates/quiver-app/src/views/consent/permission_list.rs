use gpui::prelude::*;
use gpui::{div, px, App, Div, FontWeight, IntoElement};
use quiver_state::consent::{ConsentGroup, ConsentPort};
use quiver_state::i18n::Translator;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{words, ActiveQuiver, Palette};

const TEXT_SIZE: f32 = 13.;
const GROUP_GAP: f32 = 16.;
const LINE_GAP: f32 = 6.;

fn port_row(
    port: &ConsentPort,
    service: Option<&str>,
    palette: &Palette,
) -> Div {
    let protocol = port.protocol.map(|protocol| protocol.name());
    let owner = service.unwrap_or_default().to_owned();
    let id = format!("consent.port.{}", port.name);
    div()
        .relative()
        .flex()
        .justify_between()
        .child(words(port.name.clone()))
        .child(
            div()
                .text_color(palette.muted_foreground)
                .children(protocol.map(words)),
        )
        .child(probe(id, Kind::Text, port.name.clone(), true, owner))
}

fn group(
    shown: &ConsentGroup,
    tr: &Translator,
    palette: &Palette,
) -> Div {
    let owner = shown.service.as_deref();
    let ports = shown.ports.iter();
    let rows = ports.map(|port| port_row(port, owner, palette));
    let service = shown.service.clone().map(|name| {
        div()
            .text_color(palette.muted_foreground)
            .child(words(name))
    });
    div()
        .flex()
        .flex_col()
        .gap(px(LINE_GAP))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .child(words(shown.heading(tr))),
        )
        .children(service)
        .children(rows)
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
