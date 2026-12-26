use gpui::prelude::*;
use gpui::{div, Context, Div, Window};
use quiver_ui::{LargeCardFit, LargePlaceholder};

use super::members::under_the_heading;
use crate::views::collection::{CollectionView, COLUMNS, SCREEN};
use crate::views::grid_page::{content_width, placeholders};

const PLACEHOLDERS: usize = 8;

pub(in crate::views::collection) fn loading(
    view: &CollectionView,
    window: &Window,
    cx: &Context<CollectionView>,
) -> Div {
    let width = content_width(view.app.read(cx), window);
    let cards = placeholders(SCREEN, PLACEHOLDERS, COLUMNS);
    div()
        .child(LargePlaceholder::new(
            "collection.awaited",
            LargeCardFit::page(width),
        ))
        .child(under_the_heading(cards, view, cx))
}
