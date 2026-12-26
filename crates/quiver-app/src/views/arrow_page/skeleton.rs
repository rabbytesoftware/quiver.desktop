use gpui::prelude::*;
use gpui::{div, px, relative, Div, Length};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{LargeCardFit, LargePlaceholder, Skeleton};

use super::overview::{ABOVE_A_BLOCK, FIRST_HEADING_HEIGHT};
use super::{COLUMNS_ABOVE, COLUMNS_GAP, SIDE_WIDTH, STACKED_UNTIL};

const LOADING: &str = "arrow.skeleton";
const WHOLE: f32 = 1.0;
const FACTS_ABOVE: f32 = 14.0;
const FACTS_HEIGHT: f32 = 28.0;
const FACTS_GAP: f32 = 10.0;
const TAGS: [f32; 3] = [56.0, 72.0, 48.0];
const TAG_HEIGHT: f32 = 20.0;
const BUTTONS: [f32; 2] = [92.0, 88.0];
const HEADING_WIDTH: f32 = 180.0;
const LINES: [f32; 5] = [WHOLE, WHOLE, WHOLE, WHOLE, 0.6];
const LINE: f32 = 22.0;
const LINE_BAR: f32 = 14.0;
const SECTIONS: [f32; 3] = [92.0, 64.0, 120.0];
const SECTION_GAP: f32 = 20.0;

pub(super) fn hero(width: f32) -> LargePlaceholder {
    LargePlaceholder::new("arrow.hero.awaited", LargeCardFit::page(width))
        .two_lines()
        .joined_action()
        .icon_action()
}

pub(super) fn below_the_hero(width: f32) -> Div {
    div()
        .relative()
        .child(facts())
        .child(columns(width))
        .child(probe(LOADING, Kind::Other, "", true, ""))
}

fn facts() -> Div {
    let tags = TAGS.map(|width| Skeleton::new(px(width), px(TAG_HEIGHT)));
    let buttons = BUTTONS.map(|width| Skeleton::new(px(width), px(FACTS_HEIGHT)));
    div()
        .flex()
        .items_center()
        .gap(px(FACTS_GAP))
        .mt(px(FACTS_ABOVE))
        .h(px(FACTS_HEIGHT))
        .children(tags)
        .child(div().flex_1())
        .children(buttons)
}

fn columns(width: f32) -> Div {
    let row = div()
        .flex()
        .gap(px(COLUMNS_GAP))
        .mt(px(COLUMNS_ABOVE))
        .w(px(width));
    if width <= STACKED_UNTIL {
        return row
            .flex_col()
            .child(text().w(px(width)))
            .child(panel().w(px(width)));
    }
    row.items_start()
        .child(text().flex_1().min_w_0())
        .child(panel().w(px(SIDE_WIDTH)))
}

fn text() -> Div {
    let lines = LINES.map(|share| {
        let line = div().flex().items_center().h(px(LINE));
        line.child(bar(share, LINE_BAR))
    });
    let heading = Skeleton::new(px(HEADING_WIDTH), px(FIRST_HEADING_HEIGHT)).mb(px(ABOVE_A_BLOCK));
    div()
        .debug_selector(|| "arrow.skeleton.text".into())
        .flex()
        .flex_col()
        .child(heading)
        .children(lines)
}

fn panel() -> Div {
    let sections = SECTIONS.map(|height| bar(WHOLE, height));
    div()
        .debug_selector(|| "arrow.skeleton.panel".into())
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(SECTION_GAP))
        .children(sections)
}

fn bar(
    share: f32,
    height: f32,
) -> Skeleton {
    let width: Length = relative(share).into();
    Skeleton::new(width, px(height))
}
