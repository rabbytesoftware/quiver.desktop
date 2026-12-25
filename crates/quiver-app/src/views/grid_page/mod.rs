mod back_link;
mod failed;
mod feed;
mod layout;
mod placeholders;
mod reading;
mod states;
mod tag_chips;

use gpui::prelude::*;
use gpui::{div, px, App, Div, Entity};
use quiver_ui::PageHeader;

use crate::model::AppModel;

pub use back_link::back_link;
pub use failed::{failed, failed_read};
pub use feed::{start_feed, Feed};
pub use layout::{content_width, content_width_within, page, page_no_wider_than};
pub use placeholders::{placeholder_banner, placeholder_chips, placeholders};
pub use states::notice;
pub use tag_chips::{chip_row, tag_chips};

const TITLE_ABOVE: f32 = 12.0;
const CARDS_ABOVE: f32 = 28.0;

pub fn page_header(
    screen: &str,
    title: String,
    app: &Entity<AppModel>,
    cx: &App,
) -> Div {
    div()
        .child(back_link(screen, app, cx))
        .child(div().mt(px(TITLE_ABOVE)).child(PageHeader::new(title)))
}

pub fn below_the_header(content: impl IntoElement) -> Div {
    div().mt(px(CARDS_ABOVE)).child(content)
}

pub fn placeholder_page(
    screen: &str,
    count: usize,
    columns: usize,
) -> Div {
    let cards = below_the_header(placeholders(screen, count, columns));
    div().child(placeholder_chips()).child(cards)
}

pub fn below_the_way_back(
    screen: &str,
    content: impl IntoElement,
    app: &Entity<AppModel>,
    cx: &App,
) -> Div {
    div().child(back_link(screen, app, cx)).child(content)
}
