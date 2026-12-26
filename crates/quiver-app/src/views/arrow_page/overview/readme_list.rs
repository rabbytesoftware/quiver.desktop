use gpui::prelude::*;
use gpui::{div, px, AnyElement, Div, Hsla, SharedString};
use quiver_state::arrow_details::readme::{ItemMark, ListItem};
use quiver_ui::{ActiveQuiver, READING_OPACITY};

use super::readme_text::{ReadmeText, LINE, TEXT};

const INDENT: f32 = 18.0;
const BULLET: f32 = 5.0;
const BULLET_BEFORE_THE_WORDS: f32 = 8.0;
const NUMBER_BEFORE_THE_WORDS: f32 = 4.0;

fn beside_the_words(
    mark: &ItemMark,
    ink: Hsla,
) -> Option<Div> {
    let place = div()
        .absolute()
        .top_0()
        .right_full()
        .flex()
        .items_center()
        .justify_end()
        .w(px(INDENT))
        .h(px(LINE));
    match mark {
        ItemMark::Bullet => {
            let bullet = div().flex_none().size(px(BULLET)).rounded_full().bg(ink);
            Some(place.pr(px(BULLET_BEFORE_THE_WORDS)).child(bullet))
        }
        ItemMark::Number(number) => {
            let number = div()
                .flex_none()
                .whitespace_nowrap()
                .text_size(px(TEXT))
                .line_height(px(LINE))
                .child(SharedString::from(format!("{number}.")));
            Some(place.pr(px(NUMBER_BEFORE_THE_WORDS)).child(number))
        }
        ItemMark::Box => None,
    }
}

fn item_words(
    place: String,
    item: &ListItem,
    text: &mut ReadmeText<'_>,
) -> AnyElement {
    match &item.with_code {
        Some(pieces) => text.with_code(place, pieces).into_any_element(),
        None => text.words(place, &item.text).into_any_element(),
    }
}

pub(super) fn list(
    place: &str,
    items: &[ListItem],
    text: &mut ReadmeText<'_>,
) -> Div {
    let ink = text.cx.quiver().palette.foreground.opacity(READING_OPACITY);
    let rows: Vec<Div> = items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let words = item_words(format!("{place}.{index}"), item, text);
            let mark = beside_the_words(&item.mark, ink);
            let indents = item.depth + usize::from(mark.is_some());
            let row = div().relative().children(mark).child(words);
            div().pl(px(indents as f32 * INDENT)).child(row)
        })
        .collect();
    div().children(rows)
}
