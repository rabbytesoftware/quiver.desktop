use std::time::{SystemTime, UNIX_EPOCH};

use gpui::prelude::*;
use gpui::{div, App, Context, Div, Entity, Window};
use quiver_state::downloads::FinishedDownload;
use quiver_state::i18n::en::app::CRASH_RETRY;
use quiver_state::i18n::en::arrow_page::downloads as text;
use quiver_state::tile::columns_that_fit;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{Button, ButtonSize, CardGrid, Tile, TileAction};

use super::heading::heading;
use super::job_tile::JobTile;
use super::queue::COLUMNS;
use crate::model::AppModel;
use crate::views::downloads::{DownloadsView, WIDEST};
use crate::views::grid_page::content_width_within;
use crate::views::starting;

const CLEAR: &str = "downloads.clear";

pub(in crate::views::downloads) fn finished(
    view: &DownloadsView,
    window: &Window,
    cx: &Context<DownloadsView>,
) -> Option<Div> {
    let page = view.page.clone();
    if page.finished.is_empty() {
        return None;
    }
    let app = view.app.read(cx);
    let (title, label) = (app.t(text::FINISHED), app.t(text::CLEAR));
    let clear = Button::new(CLEAR)
        .size(ButtonSize::Small)
        .label(label.clone())
        .child(probe(CLEAR, Kind::Button, label, true, ""))
        .on_click(cx.listener(|view, _, _, cx| view.clear_finished(cx)));
    let columns = columns_that_fit(COLUMNS, content_width_within(WIDEST, app, window));
    let shown = view.app.clone();
    let height = |width| Tile::height(width, true);
    let count = page.finished.len();
    let grid = CardGrid::new(count, columns, height, move |index, width, _, cx| {
        tile(&page.finished[index], width, &shown, cx).into_any_element()
    });
    Some(div().child(heading(title, Some(clear), cx)).child(grid))
}

fn tile(
    finished: &FinishedDownload,
    width: f32,
    app: &Entity<AppModel>,
    cx: &App,
) -> Tile {
    let model = app.read(cx);
    let translator = model.translator;
    let job = &finished.job;
    let row = model.services.arrows.entry(&job.namespace);
    let shown = JobTile {
        job_id: job.id.clone(),
        card: finished.tile(row.as_ref()),
        badge: translator.t(finished.result.label()),
        line: finished.line(&translator),
        facts: finished.outcome_text(now_ms()),
    };
    let request = finished.try_again(&model.services.host.id());
    let again = request.map(|request| {
        let id = format!("downloads.again.{}", job.id);
        let app = app.clone();
        TileAction::new(id, translator.t(CRASH_RETRY), move |_, _, cx| {
            starting::start(&app, request.clone(), cx);
        })
    });
    shown.show(width, app, cx).actions(again)
}

fn now_ms() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    let millis = since.map_or(0, |since| since.as_millis());
    i64::try_from(millis).unwrap_or(i64::MAX)
}
