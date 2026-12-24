mod acting;
mod actions;
mod job_buttons;
mod more_menu;
mod notice;
mod open_preview;
mod preview;

use gpui::prelude::*;
use gpui::{Context, Window};
use quiver_state::arrow_details::page::ArrowPage;
use quiver_state::domain::ArrowDetail;
use quiver_ui::{LargeCard, LargeCardFit};

pub(super) use self::open_preview::OpenPreview;
use super::art::art_of;
use super::ArrowPageView;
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
    let controls = BannerControls {
        ink: LargeCard::ink(surface.as_ref()),
        height: fit.control_height,
    };
    let art = art_of(&page.hero, detail);
    let notice = page
        .notice
        .as_ref()
        .map(|notice| notice::notice(view, notice, fit.description, controls.ink, cx));
    LargeCard::new(HERO, fit, art, surface)
        .source(page.hero.address.clone())
        .description(page.hero.description.clone())
        .notice(notice)
        .children(actions::actions(view, page, controls, cx))
}
