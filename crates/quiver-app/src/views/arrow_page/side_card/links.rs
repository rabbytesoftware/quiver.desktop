use gpui::prelude::*;
use gpui::{div, px, App, Div, FontWeight, SharedString};
use quiver_state::arrow_details::page::SideCard;
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_state::i18n::Translator;
use quiver_ui::{ActiveQuiver, WordButton};

use super::section;
use crate::views::hosted::hosted;

const LINKS: &str = "arrow.links";
const LINK_TEXT: f32 = 12.0;
const ABOVE: f32 = 2.0;
const BETWEEN: f32 = 6.0;
const UNDERLINE: f32 = 1.0;

pub(super) fn links(
    side: &SideCard,
    tr: &Translator,
    cx: &App,
) -> Option<Div> {
    if side.links.is_empty() {
        return None;
    }
    let ink = cx.quiver().palette.foreground;
    let links = side.links.iter().enumerate().map(|(index, link)| {
        let url = link.url.clone();
        let id = SharedString::from(format!("arrow.link.{index}"));
        let open = move |_: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut App| {
            cx.open_url(&url);
        };
        let link = WordButton::new(id, link.label.clone(), open)
            .written(hosted(&link.label))
            .weight(FontWeight::SEMIBOLD)
            .text(LINK_TEXT)
            .ink(ink);
        let underline = div()
            .absolute()
            .left_0()
            .bottom_0()
            .w_full()
            .h(px(UNDERLINE))
            .bg(ink);
        div().relative().max_w_full().child(link).child(underline)
    });
    let column = div()
        .flex()
        .flex_col()
        .items_start()
        .pt(px(ABOVE))
        .gap(px(BETWEEN))
        .children(links);
    let shown = section(text::LINKS, tr, cx)
        .debug_selector(|| LINKS.into())
        .child(column);
    Some(shown)
}
