mod acting;
mod actions;
mod job_buttons;
mod more_menu;
mod notice;
mod open_preview;
mod preview;

use gpui::prelude::*;
use gpui::{div, px, Context, Window};
use quiver_state::arrow_details::banner::ProgressBlock;
use quiver_state::arrow_details::page::ArrowPage;
use quiver_state::domain::ArrowDetail;
use quiver_ui::{LargeCard, LargeCardFit};

pub(super) use self::open_preview::OpenPreview;
use super::art::art_of;
use super::ArrowPageView;
use crate::model::OpenedCard;
use crate::views::banner_controls::BannerControls;
use crate::views::grid_page::content_width;

const HERO: &str = "arrow.hero";

pub(super) fn hero(
    view: &ArrowPageView,
    detail: &ArrowDetail,
    page: &ArrowPage,
    window: &Window,
    cx: &mut Context<ArrowPageView>,
) -> LargeCard {
    let app = view.app.read(cx);
    let fit = LargeCardFit::page(content_width(app, window));
    let surface = view.arrow.read(cx).banner().read(cx).surface();
    let lines = page.row.block.as_ref().map(ProgressBlock::lines);
    let art = art_of(&page.hero, detail);
    let controls = BannerControls {
        ink: LargeCard::ink(&art, surface, cx),
        height: fit.control_height_beside(lines.unwrap_or_default()),
    };
    let perch = app.perch_of_banner(view.arrow.read(cx).asked());
    let notice = page
        .notice
        .as_ref()
        .map(|notice| notice::notice(view, notice, fit.description, controls.ink, cx));
    LargeCard::new(HERO, fit, art, surface)
        .perch(perch)
        .source(page.hero.address.clone())
        .description(page.hero.description.clone())
        .notice(notice)
        .children(actions::actions(view, page, controls, cx))
}

pub(super) fn before_it_is_read(
    view: &ArrowPageView,
    card: &OpenedCard,
    window: &Window,
    cx: &Context<ArrowPageView>,
) -> LargeCard {
    let app = view.app.read(cx);
    let fit = LargeCardFit::page(content_width(app, window));
    let surface = view.arrow.read(cx).banner().read(cx).surface();
    LargeCard::new(HERO, fit, card.art.clone(), surface)
        .perch(app.perch_of_banner(&card.opens))
        .source(card.address.clone())
        .description(card.description.clone())
        .child(div().h(px(fit.control_height)))
}

#[cfg(test)]
mod tests;
