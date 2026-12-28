use gpui::prelude::*;
use gpui::{div, App, Context, Div, ElementId, Entity, SharedString, Window};
use quiver_state::downloads::{Clock, FinishedDownload, FinishedResult};
use quiver_state::i18n::en::app::CRASH_RETRY;
use quiver_state::i18n::en::arrow_page::downloads as text;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{Badge, Button, ButtonSize, CardGrid, Tile, TileAction};

use super::heading::heading;
use super::job_tile::JobTile;
use super::queue::COLUMNS;
use crate::model::AppModel;
use crate::views::downloads::DownloadsView;
use crate::views::starting;

const CLEAR: &str = "downloads.clear";

pub(in crate::views::downloads) fn finished(
    view: &DownloadsView,
    cx: &Context<DownloadsView>,
) -> Option<Div> {
    let page = view.page.clone();
    if page.finished.is_empty() {
        return None;
    }
    let app = view.app.read(cx);
    let (title, label) = (app.t(text::FINISHED), app.t(text::CLEAR));
    let clear = Button::new(CLEAR)
        .size(ButtonSize::BesideAHeading)
        .label(label.clone())
        .child(probe(CLEAR, Kind::Button, label, true, ""))
        .on_click(cx.listener(|view, _, _, cx| view.clear_finished(cx)));
    let (shown, clock) = (view.app.clone(), view.clock);
    let count = page.finished.len();
    let (own, measured, translator) = (page.clone(), page.clone(), app.translator);
    let height = move |index: usize, width, window: &mut Window, _: &mut App| {
        let card: &FinishedDownload = &measured.finished[index];
        let line = Some(card.line(&translator).into());
        Tile::height_with(width, line, card.outcome_text(&clock, &translator), window)
    };
    let grid = CardGrid::new(count, COLUMNS, height, move |index, width, _, cx| {
        tile(&page.finished[index], &clock, width, &shown, cx).into_any_element()
    });
    let grid = grid.recognising(move |holder, index| {
        let id = JobTile::id(&own.finished[index].job.id);
        *holder == ElementId::from(SharedString::from(id))
    });
    Some(div().child(heading(title, Some(clear), cx)).child(grid))
}

fn tile(
    finished: &FinishedDownload,
    clock: &Clock,
    width: f32,
    app: &Entity<AppModel>,
    cx: &App,
) -> Tile {
    let model = app.read(cx);
    let translator = model.translator;
    let job = &finished.job;
    let shown = JobTile {
        job_id: job.id.clone(),
        card: finished.tile.clone(),
        badge: Badge::new(translator.t(finished.result.label())),
        line: finished.line(&translator),
        facts: finished.outcome_text(clock, &translator),
        kept_end: None,
    };
    let request = finished.try_again(&model.services.host.id());
    let request = request.map(|request| request.named(&finished.tile.name));
    let again = request.map(|request| {
        let id = format!("downloads.again.{}", job.id);
        let app = app.clone();
        TileAction::new(id, translator.t(CRASH_RETRY), move |_, _, cx| {
            starting::start(&app, request.clone(), cx);
        })
    });
    let has_failed = matches!(finished.result, FinishedResult::Failed(_));
    shown
        .show(width, app, cx)
        .caption_whole_in_a_tooltip(has_failed)
        .actions(again)
}
