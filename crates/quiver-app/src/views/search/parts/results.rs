use gpui::prelude::*;
use gpui::{div, px, Context, Div};
use quiver_state::i18n::en::{app, search as text};
use quiver_state::i18n::Key;
use quiver_state::library::ListedArrow;
use quiver_state::search::{EmptyState, ResultsModel};
use quiver_state::tile::TileInput;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, Button, CardGrid, RuledLabel};

use crate::views::grid_page::placeholders;
use crate::views::search::{SearchView, SCREEN};
use crate::views::tiles::Cards;

const COLUMNS: usize = 3;
const PLACEHOLDERS: usize = 6;
const LABEL_ABOVE: f32 = 20.0;
const LABEL_BELOW: f32 = 14.0;
const NOTHING_ABOVE: f32 = 22.0;
const NOTHING_TEXT: f32 = 13.0;
const NOTHING_GAP: f32 = 12.0;

pub(in crate::views::search) fn results(
    view: &SearchView,
    cx: &Context<SearchView>,
) -> Div {
    let model = &view.results;
    if let Some(empty) = &model.empty {
        return nothing(view, empty, cx);
    }
    if model.narrowed_to_nothing {
        let said = view.app.read(cx).t(text::NARROW_EMPTY);
        return words("search.empty", said, cx);
    }
    let vault = (!model.vault.is_empty()).then(|| {
        labelled("search.shelf.vault", model.vault_title, view, cx).child(cards(
            view,
            model.vault.len(),
            |results| &results.vault,
        ))
    });
    let has_network = !model.network.is_empty() || model.is_asking;
    let network = has_network.then(|| {
        labelled("search.shelf.network", text::SHELF_NETWORK, view, cx)
            .child(cards(view, model.network.len(), |results| &results.network))
            .children(awaited(model))
    });
    div().children(vault).children(network)
}

fn awaited(model: &ResultsModel) -> Option<Div> {
    if !model.is_asking {
        return None;
    }
    if model.network.is_empty() {
        return Some(placeholders(SCREEN, PLACEHOLDERS, COLUMNS));
    }
    let next_row = placeholders(SCREEN, COLUMNS, COLUMNS);
    Some(next_row.mt(px(CardGrid::ROW_GAP)))
}

fn cards(
    view: &SearchView,
    count: usize,
    shelf: fn(&ResultsModel) -> &[ListedArrow],
) -> CardGrid {
    let page_of = view.path.app.as_ref().map(|app| app.namespace.clone());
    let results = view.results.clone();
    let cards = Cards {
        screen: SCREEN,
        count,
        columns: COLUMNS,
        has_heading: page_of.is_some(),
    };
    cards.grid(&view.app, move |index| TileInput {
        page_of: page_of.clone(),
        ..TileInput::from_listed(&shelf(&results)[index])
    })
}

fn labelled(
    id: &'static str,
    title: Key,
    view: &SearchView,
    cx: &Context<SearchView>,
) -> Div {
    let title = view.app.read(cx).t(title);
    let reported = probe(id, Kind::Other, title.clone(), true, "");
    div().child(
        div()
            .debug_selector(|| id.into())
            .relative()
            .mt(px(LABEL_ABOVE))
            .mb(px(LABEL_BELOW))
            .child(RuledLabel::new(title))
            .child(reported),
    )
}

fn nothing(
    view: &SearchView,
    empty: &EmptyState,
    cx: &Context<SearchView>,
) -> Div {
    let said = empty.text(&view.app.read(cx).translator);
    if *empty != EmptyState::Unreachable {
        return words("search.empty", said, cx);
    }
    let retry = view.app.read(cx).t(app::CRASH_RETRY);
    let (session, ask) = (view.session.clone(), view.path.ask());
    let button = Button::new("search.error.retry")
        .label(retry.clone())
        .child(probe("search.error.retry", Kind::Button, retry, true, ""))
        .on_click(move |_, _, _| session.restart(ask.clone()));
    words("search.error", said, cx)
        .flex()
        .flex_col()
        .items_start()
        .gap(px(NOTHING_GAP))
        .child(button)
}

fn words(
    id: &'static str,
    said: String,
    cx: &Context<SearchView>,
) -> Div {
    let reported = probe(id, Kind::Other, said.clone(), true, "");
    div()
        .debug_selector(|| id.into())
        .relative()
        .mt(px(NOTHING_ABOVE))
        .text_size(px(NOTHING_TEXT))
        .text_color(cx.quiver().palette.muted_foreground)
        .child(said)
        .child(reported)
}
