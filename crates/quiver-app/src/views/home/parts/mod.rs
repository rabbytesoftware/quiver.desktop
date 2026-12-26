mod featured;
mod shelf;
mod states;

use gpui::prelude::*;
use gpui::{div, px, Context, Div, Window};
use quiver_state::i18n::en::nav;
use quiver_ui::{LargeCardFit, LargePlaceholder, PageHeader};

use super::HomeView;
use crate::views::grid_page::content_width;

pub(super) use states::{empty, unreachable};

const BELOW_THE_TITLE: f32 = 24.0;

pub(super) fn shelves(
    view: &HomeView,
    window: &Window,
    cx: &Context<HomeView>,
) -> Div {
    let first = view.model.popular.hero.as_ref();
    let hero = first.map(|first| featured::card(view, first, window, cx));
    let awaited = view.model.is_awaiting_popular().then(|| {
        let width = content_width(view.app.read(cx), window);
        LargePlaceholder::new("home.awaited", LargeCardFit::page(width))
            .two_lines()
            .icon_action()
            .details()
    });
    let shelves = view.shelves.iter();
    let shelves = shelves.map(|(section, cards)| shelf::shelf(view, *section, cards, cx));
    let shelves: Vec<Div> = shelves.collect();
    div()
        .child(titled(view, cx))
        .children(hero)
        .children(awaited)
        .children(shelves)
}

fn titled(
    view: &HomeView,
    cx: &Context<HomeView>,
) -> Div {
    let title = view.app.read(cx).t(nav::DISCOVER);
    div().mb(px(BELOW_THE_TITLE)).child(PageHeader::new(title))
}
