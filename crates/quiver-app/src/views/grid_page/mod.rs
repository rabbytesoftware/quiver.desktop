mod back_link;
mod feed;
mod layout;
mod states;

use gpui::prelude::*;
use gpui::{div, px, App, Div, Entity};
use quiver_ui::{Chip, PageHeader};

use crate::model::AppModel;

pub use back_link::back_link;
pub use feed::{start_feed, Feed};
pub use layout::{content_width, content_width_within, page, page_no_wider_than};
pub use states::{error_state, notice, placeholders, skeleton, unreachable_core};

const TITLE_ABOVE: f32 = 12.0;
const CHIPS_ABOVE: f32 = 18.0;
const CHIP_GAP: f32 = 8.0;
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

pub fn chip_row(chips: impl IntoIterator<Item = Chip>) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap(px(CHIP_GAP))
        .mt(px(CHIPS_ABOVE))
        .children(chips)
}

pub fn below_the_header(content: impl IntoElement) -> Div {
    div().mt(px(CARDS_ABOVE)).child(content)
}
