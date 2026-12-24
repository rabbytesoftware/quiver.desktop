mod featured;
mod shelf;
mod states;

use gpui::prelude::*;
use gpui::{div, px, Context, Div, Window};
use quiver_state::i18n::en::nav;
use quiver_ui::PageHeader;

use super::HomeView;

pub(super) use states::{empty, unreachable};

const BELOW_THE_TITLE: f32 = 24.0;

pub(super) fn shelves(
    view: &HomeView,
    window: &Window,
    cx: &Context<HomeView>,
) -> Div {
    let hero = view
        .model
        .popular
        .hero
        .as_ref()
        .map(|first| featured::card(view, first, window, cx));
    let shelves = view.shelves.iter();
    let shelves = shelves.map(|(section, cards)| shelf::shelf(view, *section, cards, cx));
    let shelves: Vec<Div> = shelves.collect();
    div()
        .child(titled(view, cx))
        .children(hero)
        .children(shelves)
}

fn titled(
    view: &HomeView,
    cx: &Context<HomeView>,
) -> Div {
    let title = view.app.read(cx).t(nav::DISCOVER);
    div().mb(px(BELOW_THE_TITLE)).child(PageHeader::new(title))
}
