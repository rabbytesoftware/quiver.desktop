use gpui::prelude::*;
use gpui::{div, px, relative, Div, Length};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{LargeCardFit, Skeleton};

use super::{COLUMNS_ABOVE, COLUMNS_GAP, SIDE_WIDTH, STACKED_UNTIL};

const LOADING: &str = "arrow.skeleton";
const WHOLE: f32 = 1.0;
const TITLE_SHARE: f32 = 0.6;
const DESCRIPTION_SHARES: [f32; 2] = [WHOLE, 0.7];
const DESCRIPTION_BAR: f32 = 14.0;
const ACTION_WIDTH: f32 = 120.0;
const FACTS_ABOVE: f32 = 14.0;
const FACTS_HEIGHT: f32 = 28.0;
const FACTS_GAP: f32 = 10.0;
const TAGS: [f32; 3] = [56.0, 72.0, 48.0];
const TAG_HEIGHT: f32 = 20.0;
const BUTTONS: [f32; 2] = [96.0, 84.0];
const HEADING_WIDTH: f32 = 180.0;
const HEADING_HEIGHT: f32 = 22.0;
const HEADING_BELOW: f32 = 16.0;
const LINES: [f32; 5] = [WHOLE, WHOLE, WHOLE, WHOLE, 0.6];
const LINE: f32 = 22.0;
const LINE_BAR: f32 = 14.0;
const SECTIONS: [f32; 3] = [92.0, 64.0, 120.0];
const SECTION_GAP: f32 = 20.0;

pub(in crate::views) fn hero(width: f32) -> Div {
    let fit = LargeCardFit::page(width);
    let words = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .justify_center()
        .gap(px(fit.gap))
        .px(px(fit.padding_x))
        .py(px(fit.padding_y))
        .child(Skeleton::new(relative(TITLE_SHARE), px(fit.title)))
        .children(DESCRIPTION_SHARES.map(|share| bar(share, DESCRIPTION_BAR)))
        .child(Skeleton::new(px(ACTION_WIDTH), px(fit.control_height)));
    let art = Skeleton::new(px(fit.banner_width), px(fit.banner_height()))
        .square()
        .debug_selector(|| "arrow.skeleton.art".into());
    let card = div()
        .debug_selector(|| "arrow.skeleton.hero".into())
        .flex()
        .w(px(width));
    match fit.is_stacked {
        true => card.flex_col().child(art).child(words),
        false => card.child(words).child(art),
    }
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
    let heading = Skeleton::new(px(HEADING_WIDTH), px(HEADING_HEIGHT)).mb(px(HEADING_BELOW));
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
