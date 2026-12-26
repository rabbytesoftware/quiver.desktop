use gpui::prelude::*;
use gpui::{div, px, relative, App, Div, Window};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{CardGrid, Chip, LargeCardFit, Skeleton, Tile};

use super::tag_chips::chips_in_a_row;
use crate::views::arrow_page::skeleton;

const CAPTION_BAR: f32 = 12.0;
const CAPTION_SHARES: [f32; 2] = [1.0, 0.7];
const TAG_WIDTHS: [f32; 6] = [39.0, 72.0, 64.0, 88.0, 56.0, 76.0];

pub fn placeholders(
    screen: &str,
    count: usize,
    columns: usize,
) -> Div {
    let height = |_, width, _: &mut Window, _: &mut App| Tile::height(width);
    let grid = CardGrid::new(count, columns, height, |_, width, _, _| {
        card(width).into_any_element()
    });
    let id = format!("{screen}.skeleton");
    div()
        .relative()
        .child(grid)
        .child(probe(id, Kind::Other, "", true, ""))
}

pub fn placeholder_tags() -> Div {
    placeholder_chips(&TAG_WIDTHS)
}

pub fn placeholder_chips(widths: &[f32]) -> Div {
    let chips = widths.iter();
    chips_in_a_row().children(chips.map(|width| Skeleton::new(px(*width), px(Chip::HEIGHT))))
}

pub fn placeholder_banner(
    fit: LargeCardFit,
    width: f32,
) -> Div {
    div()
        .min_h(px(fit.height()))
        .child(skeleton::hero(fit, width))
}

fn card(width: f32) -> Div {
    let lines = CAPTION_SHARES.map(|share| {
        let bar = Skeleton::new(relative(share), px(CAPTION_BAR));
        div()
            .flex()
            .items_center()
            .h(px(Tile::CAPTION_LINE))
            .child(bar)
    });
    let caption = div().mt(px(Tile::CAPTION_ABOVE)).children(lines);
    let picture = Skeleton::new(px(width), px(width / 2.0)).square();
    div().child(picture).child(caption)
}
