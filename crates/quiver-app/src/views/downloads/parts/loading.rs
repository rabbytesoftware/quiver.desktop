use gpui::prelude::*;
use gpui::{div, px, relative, App, Div};
use quiver_state::i18n::en::arrow_page::downloads as text;
use quiver_ui::{DotBar, LargeCardFit, LargePlaceholder, Skeleton};

use super::heading::heading;
use super::queue::COLUMNS;
use crate::views::downloads::{DownloadsView, SCREEN};
use crate::views::grid_page::placeholders_with_headings;

const WHOLE: f32 = 1.0;

pub(in crate::views::downloads) fn loading(
    view: &DownloadsView,
    width: f32,
    cx: &App,
) -> Div {
    let queue = view.app.read(cx).t(text::QUEUE);
    let bar = Skeleton::new(relative(WHOLE), px(DotBar::HEIGHT)).square();
    let banner = LargePlaceholder::new("downloads.current.awaited", LargeCardFit::download(width));
    div()
        .child(banner.icon().icon_action())
        .child(bar)
        .child(heading(queue, None, cx))
        .child(placeholders_with_headings(SCREEN, COLUMNS, COLUMNS))
}
