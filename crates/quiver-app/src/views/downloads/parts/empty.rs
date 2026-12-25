use gpui::prelude::*;
use gpui::{div, px, Context, Div};
use quiver_state::i18n::en::arrow_page::downloads as text;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::ActiveQuiver;

use crate::views::downloads::DownloadsView;

const AROUND: f32 = 28.0;
const TEXT: f32 = 13.0;

pub(in crate::views::downloads) fn nothing(
    view: &DownloadsView,
    cx: &Context<DownloadsView>,
) -> Div {
    let words = view.app.read(cx).t(text::NOTHING);
    let reported = probe("downloads.empty", Kind::Other, words.clone(), true, "");
    div()
        .debug_selector(|| "downloads.empty".into())
        .relative()
        .my(px(AROUND))
        .text_size(px(TEXT))
        .text_color(cx.quiver().palette.muted_foreground)
        .child(words)
        .child(reported)
}
