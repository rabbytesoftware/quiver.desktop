use std::time::{Duration, Instant};

use gpui::{Entity, Modifiers, Render, TestAppContext, VisualTestContext};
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
const HOVERS: u32 = 60;
const APP: &str = "github.com/generated/arrow-00000";

fn hovered(
    page: &str,
    cards: [String; 2],
    window: &mut VisualTestContext,
) {
    let places = cards.map(|card| {
        let id = Box::leak(card.into_boxed_str());
        window.debug_bounds(id).expect(id).center()
    });
    let mut slowest = Duration::ZERO;
    let begun = Instant::now();
    for (_, at) in (0..HOVERS).zip(places.into_iter().cycle()) {
        let from = Instant::now();
        window.simulate_mouse_move(at, None, Modifiers::none());
        slowest = slowest.max(from.elapsed());
    }
    let average = begun.elapsed() / HOVERS;
    println!("{page}: {average:?} for one hover, {slowest:?} at most");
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

fn extensions_page(
    app: Entity<AppModel>,
    cx: &mut TestAppContext,
) {
    let parent = AppInField {
        namespace: APP.into(),
        name: "Generated Arrow 00000".into(),
        icon: None,
        accepts: Vec::new(),
    };
    let path = SearchPath::in_app(parent, "");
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
    hovered("extensions of an app", cards, window);
}

#[gpui::test]
#[ignore = "a measurement for docs/performance.md, run by hand"]
fn hovering_over_cards_with_a_thousand_arrows(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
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
    extensions_page(app, cx);
}
