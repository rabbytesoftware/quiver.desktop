use gpui::prelude::*;
use gpui::{div, px, App, Div, SharedString};
use quiver_ui::Chip;

const CHIPS_ABOVE: f32 = 18.0;
const CHIP_GAP: f32 = 8.0;

pub(super) fn chips_in_a_row() -> Div {
    let row = div().flex().flex_wrap().gap(px(CHIP_GAP));
    row.mt(px(CHIPS_ABOVE))
}

pub fn chip_row(chips: impl IntoIterator<Item = Chip>) -> Div {
    chips_in_a_row().children(chips)
}

pub fn tag_chips(
    screen: &str,
    all: String,
    tags: &[String],
    chosen: Option<&str>,
    choose: impl Fn(Option<String>, &mut App) + Clone + 'static,
) -> Div {
    let chip = |name: &str, label: String, tag: Option<String>| {
        let id = SharedString::from(format!("{screen}.chip.{name}"));
        let choose = choose.clone();
        Chip::new(id, label)
            .selected(chosen == tag.as_deref())
            .on_click(move |_, _, cx| choose(tag.clone(), cx))
    };
    let first = chip("all", all, None);
    let tags = tags
        .iter()
        .map(|tag| chip(tag, tag.clone(), Some(tag.clone())));
    chip_row([first].into_iter().chain(tags))
}
