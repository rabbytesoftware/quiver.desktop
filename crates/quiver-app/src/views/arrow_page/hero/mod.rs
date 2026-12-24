mod acting;
mod actions;
mod job_buttons;
mod more_menu;
mod notice;
mod open_preview;
mod preview;

use gpui::prelude::*;
use gpui::{Context, Window};
use quiver_state::arrow_details::page::{ArrowPage, Hero};
use quiver_state::domain::ArrowDetail;
use quiver_state::tile::{build_tile, TileInput};
use quiver_ui::{LargeCard, LargeCardFit};

pub(super) use self::open_preview::OpenPreview;
use super::ArrowPageView;
use crate::views::banner_controls::BannerControls;
use crate::views::grid_page::content_width;
use crate::views::tiles;

const HERO: &str = "arrow.hero";

fn drawn(
    hero: &Hero,
    detail: &ArrowDetail,
) -> TileInput {
    TileInput {
        banner: hero.banner.clone(),
        icon: hero.icon.clone(),
        ..TileInput::arrow(&detail.namespace, &hero.name)
    }
}

pub(super) fn hero(
    view: &ArrowPageView,
    detail: &ArrowDetail,
    page: &ArrowPage,
    window: &Window,
    cx: &mut Context<ArrowPageView>,
) -> LargeCard {
    let app = view.app.read(cx);
    let fit = LargeCardFit::page(content_width(app, window));
    let surface = view.banner.read(cx).surface();
    let controls = BannerControls {
        ink: LargeCard::ink(surface.as_ref()),
        height: fit.control_height,
    };
    let art = tiles::art(&build_tile(&drawn(&page.hero, detail)));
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
