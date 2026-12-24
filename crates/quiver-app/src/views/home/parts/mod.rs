mod featured;
mod shelf;
mod states;

use gpui::prelude::*;
use gpui::{div, px, Context, Div, Window};
use quiver_state::home::HomeModel;
use quiver_state::i18n::en::nav;
use quiver_ui::PageHeader;

use super::HomeView;

pub(super) use states::{empty, unreachable};

const BELOW_THE_TITLE: f32 = 24.0;

pub(super) fn shelves(
    view: &HomeView,
    model: &HomeModel,
    window: &Window,
    cx: &mut Context<HomeView>,
) -> Div {
    let hero = model
        .popular
        .hero
        .as_ref()
        .map(|first| featured::card(view, first, window, cx));
    let shelves: Vec<Div> = model
        .sections
        .iter()
        .map(|section| shelf::shelf(view, *section, model, window, cx))
        .collect();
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
