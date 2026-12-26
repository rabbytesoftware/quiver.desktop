use gpui::prelude::*;
use gpui::{div, px, relative, App, Div, SharedString, Window};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{CardGrid, Chip, Skeleton, Tile};

use super::tag_chips::chips_in_a_row;

const CAPTION_BAR: f32 = 12.0;
const CAPTION_SHARES: [f32; 2] = [1.0, 0.7];
const TAG_WIDTHS: [f32; 6] = [39.0, 72.0, 64.0, 88.0, 56.0, 76.0];

pub fn placeholders(
    screen: &str,
    count: usize,
    columns: usize,
) -> Div {
    let height = |_, width, _: &mut Window, _: &mut App| Tile::height(width);
    let own = screen.to_owned();
    let grid = CardGrid::new(count, columns, height, move |index, width, _, _| {
        card(&own, index, width, 0.0).into_any_element()
    });
    reported(screen, grid)
}

pub fn placeholders_with_headings(
    screen: &str,
    count: usize,
    columns: usize,
) -> Div {
    let height = |_, width, window: &mut Window, _: &mut App| {
        let nothing = SharedString::default();
        Tile::height_with(width, Some(nothing.clone()), nothing, window)
    };
    let own = screen.to_owned();
    let grid = CardGrid::new(count, columns, height, move |index, width, _, _| {
        card(&own, index, width, Tile::CAPTION_GAP).into_any_element()
    });
    reported(screen, grid)
}

fn reported(
    screen: &str,
    grid: CardGrid,
) -> Div {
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

fn card(
    screen: &str,
    index: usize,
    width: f32,
    gap: f32,
) -> Div {
    let lines = CAPTION_SHARES.map(|share| {
        let bar = Skeleton::new(relative(share), px(CAPTION_BAR));
        div()
            .flex()
            .items_center()
            .h(px(Tile::CAPTION_LINE))
            .child(bar)
    });
    let caption = div()
        .flex()
        .flex_col()
        .gap(px(gap))
        .mt(px(Tile::CAPTION_ABOVE))
        .children(lines);
    let picture = Skeleton::new(px(width), px(width / 2.0)).square();
    let selector = format!("{screen}.awaited.{index}");
    div()
        .debug_selector(move || selector)
        .child(picture)
        .child(caption)
}
