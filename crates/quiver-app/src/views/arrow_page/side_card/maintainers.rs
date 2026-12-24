use gpui::prelude::*;
use gpui::{div, px, App, Div, FontWeight, SharedString};
use quiver_state::arrow_details::page::SideCard;
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_state::i18n::Translator;
use quiver_state::tile::initial_of;
use quiver_theme::Radius;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::ActiveQuiver;

use super::{section, ROW_TEXT};

const MAINTAINERS: &str = "arrow.maintainers";
const INITIAL: f32 = 24.0;
const INITIAL_TEXT: f32 = 11.0;
const GAP: f32 = 10.0;
const BETWEEN: f32 = 8.0;

fn maintainer(
    name: &str,
    cx: &App,
) -> Div {
    let palette = cx.quiver().palette;
    let initial = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(INITIAL))
        .rounded(px(Radius::BADGE))
        .bg(palette.soft_strong)
        .text_size(px(INITIAL_TEXT))
        .child(initial_of(name));
    div()
        .flex()
        .items_center()
        .gap(px(GAP))
        .text_size(px(ROW_TEXT))
        .font_weight(FontWeight::SEMIBOLD)
        .child(initial)
        .child(
            div()
                .min_w_0()
                .truncate()
                .child(SharedString::from(name.to_owned())),
        )
}

pub(super) fn maintainers(
    side: &SideCard,
    tr: &Translator,
    cx: &App,
) -> Option<Div> {
    if side.maintainers.is_empty() {
        return None;
    }
    let names: Vec<&str> = side
        .maintainers
        .iter()
        .map(|credit| credit.name.as_str())
        .collect();
    let rows = names.iter().map(|name| maintainer(name, cx));
    let label = tr.t(text::MAINTAINERS);
    let shown = section(text::MAINTAINERS, tr, cx)
        .relative()
        .child(div().flex().flex_col().gap(px(BETWEEN)).children(rows))
        .child(probe(
            MAINTAINERS,
            Kind::Text,
            label,
            true,
            names.join(", "),
        ));
    Some(shown)
}
