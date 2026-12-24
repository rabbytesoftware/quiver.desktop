use gpui::prelude::*;
use gpui::{div, px, App, Div, FontWeight, SharedString};
use quiver_state::arrow_details::page::SideCard;
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_state::i18n::Translator;
use quiver_ui::WordButton;

use super::section;

const LINK_TEXT: f32 = 12.0;
const BETWEEN: f32 = 6.0;

pub(super) fn links(
    side: &SideCard,
    tr: &Translator,
    cx: &App,
) -> Option<Div> {
    if side.links.is_empty() {
        return None;
    }
    let links = side.links.iter().enumerate().map(|(index, link)| {
        let url = link.url.clone();
        let id = SharedString::from(format!("arrow.link.{index}"));
        let open = move |_: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut App| {
            cx.open_url(&url);
        };
        WordButton::new(id, link.label.clone(), open)
            .weight(FontWeight::SEMIBOLD)
            .underlined()
    });
    let column = div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(BETWEEN))
        .text_size(px(LINK_TEXT))
        .children(links);
    Some(section(text::LINKS, tr, cx).child(column))
}
