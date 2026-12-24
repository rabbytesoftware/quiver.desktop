use gpui::prelude::*;
use gpui::{div, px, App, Context, Div, Entity, Window};
use quiver_state::downloads::{share_of, CardStage, DownloadCard, DropTarget, JobButton};
use quiver_state::i18n::en::arrow_page::downloads as text;
use quiver_state::namespace::bare_namespace;
use quiver_state::tile::columns_that_fit;
use quiver_ui::{ActiveQuiver, CardGrid, IconName, Tile, TileAction};

use super::heading::heading;
use super::job_tile::JobTile;
use crate::views::carried_arrow::CarriedArrow;
use crate::views::downloads::carried_job::CarriedJob;
use crate::views::downloads::{DownloadsView, WIDEST};
use crate::views::grid_page::content_width_within;
use crate::views::tiles;

pub(super) const COLUMNS: usize = 3;
const LINE_WIDTH: f32 = 2.0;
const LINE_OUTSIDE: f32 = -8.0;

pub(in crate::views::downloads) fn queue(
    view: &DownloadsView,
    window: &Window,
    cx: &Context<DownloadsView>,
) -> Option<Div> {
    let page = view.page.clone();
    if page.waiting.is_empty() {
        return None;
    }
    let app = view.app.read(cx);
    let title = app.t(text::QUEUE);
    let columns = columns_that_fit(COLUMNS, content_width_within(WIDEST, app, window));
    let places = page.places(&app.translator);
    let shown = cx.entity();
    let height = |width| Tile::height(width, true);
    let count = page.waiting.len();
    let grid = CardGrid::new(count, columns, height, move |index, width, _, cx| {
        let (card, place) = (&page.waiting[index], places[index].clone());
        slot(&shown, card, place, width, cx).into_any_element()
    });
    Some(div().child(heading(title, None, cx)).child(grid))
}

fn slot(
    view: &Entity<DownloadsView>,
    card: &DownloadCard,
    place: String,
    width: f32,
    cx: &App,
) -> Div {
    let tile = tile(view, card, place, width, cx);
    let slot = div().relative().w(px(width));
    if card.stage == CardStage::Installing {
        return slot.child(tile);
    }
    let (over, dropped) = (view.clone(), view.clone());
    let job = card.job_id.clone();
    slot.on_drag_move::<CarriedJob>(move |event, _, cx| {
        over.update(cx, |view, cx| view.over_card(&job, event, cx));
    })
    .on_drop::<CarriedJob>(move |job, _, cx| {
        dropped.update(cx, |view, cx| view.drop_job(job, cx));
    })
    .child(carried_by(tile, view, card, cx))
    .children(drop_line(view, card, cx))
}

fn carried_by(
    tile: Tile,
    view: &Entity<DownloadsView>,
    card: &DownloadCard,
    cx: &App,
) -> Tile {
    let host = view.read(cx).app.read(cx).services.host.id();
    let icon = tiles::icon_of(&card.tile(None));
    let is_lifted = CarriedArrow::is_lifted(&host, &card.namespace, cx);
    let carried = CarriedJob {
        id: card.job_id.clone(),
        arrow: CarriedArrow::new(host, &card.namespace, card.name.clone(), icon),
    };
    tile.dragged(card.is_moving || is_lifted)
        .on_drag(carried, CarriedJob::lift)
}

fn drop_line(
    view: &Entity<DownloadsView>,
    card: &DownloadCard,
    cx: &App,
) -> Option<Div> {
    let over = view.read(cx).over.as_ref();
    let over = over.filter(|over| cx.has_active_drag() && over.is_beside(&card.job_id))?;
    let line = div()
        .absolute()
        .top_0()
        .bottom_0()
        .w(px(LINE_WIDTH))
        .bg(cx.quiver().palette.foreground);
    match over {
        DropTarget::After(_) => Some(line.right(px(LINE_OUTSIDE))),
        DropTarget::Before(_) | DropTarget::Now => Some(line.left(px(LINE_OUTSIDE))),
    }
}

fn tile(
    view: &Entity<DownloadsView>,
    card: &DownloadCard,
    place: String,
    width: f32,
    cx: &App,
) -> Tile {
    let app = &view.read(cx).app;
    let model = app.read(cx);
    let row = model.services.arrows.entry(&card.namespace);
    let shown = JobTile {
        job_id: card.job_id.clone(),
        card: card.tile(row.as_ref()),
        badge: place,
        line: card.line(&model.translator),
        facts: card.waiting_text(&model.translator),
    };
    let share = share_of(card.facts.received, card.facts.total);
    let buttons = card.buttons.iter();
    shown
        .show(width, app, cx)
        .progress(share.filter(|share| *share > 0.0))
        .actions(buttons.map(|button| action(view, card, *button, cx)))
}

fn action(
    view: &Entity<DownloadsView>,
    card: &DownloadCard,
    button: JobButton,
    cx: &App,
) -> TileAction {
    let (name, icon, label) = match button {
        JobButton::Cancel => ("cancel", IconName::X, text::REMOVE_FROM_QUEUE),
        _ => ("now", IconName::ArrowLineDown, button.label()),
    };
    let id = format!("downloads.{name}.{}", bare_namespace(&card.namespace));
    let label = view.read(cx).app.read(cx).t(label);
    let (view, job) = (view.clone(), card.job_id.clone());
    TileAction::new(id, label, move |_, _, cx| {
        view.update(cx, |view, cx| view.press(job.clone(), button, cx));
    })
    .icon(icon)
}
