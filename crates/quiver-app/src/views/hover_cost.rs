use std::time::{Duration, Instant};

use gpui::{px, size, Entity, Modifiers, Render, TestAppContext, VisualTestContext};
use quiver_state::domain::{Extends, SearchEntry};
use quiver_state::search::{AppInField, SearchPath};
use quiver_state::store::SearchJob;

use super::library::LibraryView;
use super::recommended::RecommendedView;
use super::search::{session::session, SearchView};
use super::showing::{app_of_the_boards, show};
use crate::demo::testing::fill_library;
use crate::model::AppModel;

const ARROWS: usize = 1000;
const FOUND: usize = 200;
const HOVERS: usize = 60;
const WINDOW: (f32, f32) = (1440.0, 900.0);
const APP: &str = "github.com/generated/arrow-00000";

fn hovered(
    page: &str,
    cards: [String; 2],
    window: &mut VisualTestContext,
) {
    window.simulate_resize(size(px(WINDOW.0), px(WINDOW.1)));
    window.run_until_parked();
    let places = cards.map(|card| {
        let id = Box::leak(card.into_boxed_str());
        window.debug_bounds(id).expect(id).center()
    });
    let mut costs: Vec<Duration> = (0..HOVERS)
        .zip(places.into_iter().cycle())
        .map(|(_, at)| {
            let from = Instant::now();
            window.simulate_mouse_move(at, None, Modifiers::none());
            from.elapsed()
        })
        .collect();
    costs.sort();
    let (median, slowest) = (costs[costs.len() / 2], costs[costs.len() - 1]);
    println!("{page}: {median:?} for one hover, {slowest:?} at most");
}

fn measure<V: Render>(
    page: &str,
    cards: [String; 2],
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut gpui::Context<V>) -> V,
) {
    let (_, window) = show(cx, build);
    hovered(page, cards, window);
}

fn generated(number: usize) -> String {
    format!("github.com/generated/arrow-{number:05}")
}

fn extension(number: usize) -> SearchEntry {
    SearchEntry {
        namespace: format!("github.com/found/extension-{number:05}"),
        name: format!("Extension {number:05}"),
        versions: vec!["v1".into()],
        extends: Some(Extends {
            namespace: APP.into(),
            ..Extends::default()
        }),
        ..SearchEntry::default()
    }
}

fn found_extensions(
    page: &str,
    path: SearchPath,
    app: Entity<AppModel>,
    cx: &mut TestAppContext,
) {
    let (_, window) = cx.add_window_view(|window, cx| SearchView::new(app, path, window, cx));
    let store = window.update(|_, cx| session(cx)).store.clone();
    store.begin_pass(SearchJob {
        id: "many".into(),
        expires_at: "2099-01-01T00:00:00Z".into(),
    });
    for number in 0..FOUND {
        store.receive(extension(number));
    }
    window.run_until_parked();
    let cards = [0, 1].map(|number| format!("search.tile.{}", extension(number).namespace));
    hovered(page, cards, window);
}

fn parent() -> AppInField {
    AppInField {
        namespace: APP.into(),
        name: "Generated Arrow 00000".into(),
        icon: None,
        accepts: Vec::new(),
    }
}

#[gpui::test]
#[ignore = "a measurement for docs/performance.md, run by hand"]
async fn hovering_over_cards_with_a_thousand_arrows(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
    app.read_with(cx, |app, _| fill_library(app, ARROWS));
    let cards = [0, 1].map(|number| format!("library.tile.{}", generated(number)));
    let shown = app.clone();
    measure("library", cards, cx, |cx| LibraryView::new(shown, cx));
    let found = app.read_with(cx, |app, _| {
        let home = app.home.snapshot().data.expect("the demo has shelves");
        let all = home.shelves.into_iter().flat_map(|shelf| shelf.arrows);
        all.map(|arrow| arrow.namespace).take(2).collect::<Vec<_>>()
    });
    let cards = [0, 1].map(|index: usize| format!("recommended.tile.{}", found[index]));
    let shown = app.clone();
    measure("popular", cards, cx, |cx| RecommendedView::new(shown, cx));
    let extensions = SearchPath::in_app(parent(), "");
    found_extensions("extensions of an app", extensions, app.clone(), cx);
    let search = SearchPath::everything("extension");
    found_extensions("search that finds extensions", search, app, cx);
}
