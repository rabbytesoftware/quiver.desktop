use gpui::prelude::*;
use gpui::{px, relative, App, Div};
use quiver_state::i18n::en::arrow_page::downloads as text;
use quiver_ui::{DotBar, LargeCardFit, Skeleton};

use super::heading::heading;
use super::queue::COLUMNS;
use crate::views::downloads::{DownloadsView, SCREEN};
use crate::views::grid_page::{placeholder_banner, placeholders};

const WHOLE: f32 = 1.0;

pub(in crate::views::downloads) fn loading(
    view: &DownloadsView,
    width: f32,
    cx: &App,
) -> Div {
    let queue = view.app.read(cx).t(text::QUEUE);
    let bar = Skeleton::new(relative(WHOLE), px(DotBar::HEIGHT)).square();
    placeholder_banner(LargeCardFit::download(width), width)
        .child(bar)
        .child(heading(queue, None, cx))
        .child(placeholders(SCREEN, COLUMNS, COLUMNS))
}
