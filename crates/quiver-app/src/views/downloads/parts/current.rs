use gpui::prelude::*;
use gpui::{div, point, px, App, BoxShadow, Context, Div, Window};
use quiver_state::downloads::{share_of, CardStage, DownloadCard, DropTarget};
use quiver_state::i18n::format::format_percent;
use quiver_state::tile::build_tile;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, ArtLook, BarNumbers, DotBar, LargeCard, LargeCardFit};

use super::banner_buttons::banner_button;
use crate::views::banner_controls::BannerControls;
use crate::views::downloads::carried_job::CarriedJob;
use crate::views::downloads::{DownloadsView, WIDEST};
use crate::views::grid_page::content_width_within;
use crate::views::tiles;

const LARGE: &str = "downloads.current";
const RING: f32 = 2.0;
const PROGRESS: &str = "downloads.progress";

pub(in crate::views::downloads) fn current(
    view: &DownloadsView,
    card: &DownloadCard,
    window: &Window,
    cx: &mut Context<DownloadsView>,
) -> Div {
    let is_over = cx.has_active_drag() && view.over == Some(DropTarget::Now);
    let ring = is_over.then(|| BoxShadow {
        color: cx.quiver().palette.tint,
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(RING),
    });
    let over = cx.listener(|view, event, _, cx| view.over_large_card(event, cx));
    let dropped = cx.listener(|view, job: &CarriedJob, _, cx| view.drop_job(job, cx));
    let large = div()
        .shadow(ring.into_iter().collect())
        .on_drag_move(over)
        .on_drop(dropped)
        .child(large_card(view, card, window, cx));
    div().child(large).child(bar(view, card, window, cx))
}

fn large_card(
    view: &DownloadsView,
    card: &DownloadCard,
    window: &Window,
    cx: &Context<DownloadsView>,
) -> LargeCard {
    let surface = view.banner.read(cx).surface();
    let app = view.app.read(cx);
    let fit = LargeCardFit::download(width_of(view, window, cx));
    let controls = BannerControls {
        ink: LargeCard::ink(surface.as_ref()),
        height: fit.control_height,
    };
    let art = tiles::art(&build_tile(&card.tile));
    let icon = art.arrow_icon();
    let line = card.line(&app.translator);
    let place = format!("{LARGE}:{}", card.namespace);
    let host = app.services.host.id();
    let opened = tiles::opened(&host, &card.tile, place, ArtLook::Banner);
    let perch = app.perch_of(&opened);
    let opens = view.app.clone();
    let buttons = card.buttons.iter();
    let buttons = buttons.map(|button| banner_button(card, *button, controls, view, cx));
    LargeCard::new(LARGE, fit, art, surface)
        .source(card.namespace.clone())
        .icon(icon)
        .description(line)
        .perch(perch)
        .on_banner(move |_, _, cx| {
            opens.update(cx, |app, cx| app.open_card(opened.clone(), cx));
        })
        .children(buttons)
}

fn width_of(
    view: &DownloadsView,
    window: &Window,
    cx: &App,
) -> f32 {
    content_width_within(WIDEST, view.app.read(cx), window)
}

fn bar(
    view: &DownloadsView,
    card: &DownloadCard,
    window: &Window,
    cx: &Context<DownloadsView>,
) -> Div {
    let translator = view.app.read(cx).translator;
    let facts = card.facts_text(&translator);
    let reported = probe(PROGRESS, Kind::Other, facts.spoken(), true, "");
    let reached = share_of(card.facts.received, card.facts.total);
    let numbers = BarNumbers {
        percent: reached.map(|share| format_percent(f64::from(share)).into()),
        stage: facts.stage.into(),
        kept_end: facts.kept_end.map(Into::into),
        step: facts.step.map(Into::into),
        speed: facts.speed.map(Into::into),
        time_left: facts.time_left.map(Into::into),
        size: Some(facts.size.into()),
    };
    let bar = DotBar::new(PROGRESS, width_of(view, window, cx), numbers)
        .reached(card.reach())
        .paused(card.job.stage == CardStage::Paused);
    div().relative().child(bar).child(reported)
}
