use gpui::TestAppContext;

use super::*;
use crate::demo::testing::fill_library;
use crate::demo::{apply_scenario, Scenario};
use crate::views::showing::{app_of_the_boards, click, is_shown, point_at, show};

const RUNNING: &str = "library.tile.github.com/rabbyte/minecraft";
const READY: &str = "library.tile.github.com/rabbyte/factorio";

#[gpui::test]
async fn each_chip_chooses_the_arrows_it_names(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
    let (view, window) = show(cx, |cx| LibraryView::new(app, cx));
    for filter in [
        LibraryFilter::Running,
        LibraryFilter::Updates,
        LibraryFilter::All,
    ] {
        click(window, chip_id(filter));
        assert_eq!(view.read_with(window, |view, _| view.filter), filter);
    }
}

#[gpui::test]
async fn only_the_cards_of_the_chosen_chip_are_shown(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
    let (_, window) = show(cx, |cx| {
        let mut view = LibraryView::new(app, cx);
        view.choose(LibraryFilter::Running, cx);
        view
    });
    let seen = [RUNNING, READY].map(|card| is_shown(window, card));
    assert_eq!(seen, [true, false]);
}

#[gpui::test]
async fn an_empty_library_leads_to_the_search(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
    app.read_with(cx, |app, _| apply_scenario(app, Scenario::Empty));
    let shown = app.clone();
    let (_, window) = show(cx, |cx| LibraryView::new(shown, cx));
    click(window, "library.empty.search");
    let route = app.read_with(window, |app, _| app.route().clone());
    let query = String::new();
    assert_eq!(route, Route::Search { query });
}

#[gpui::test]
async fn a_long_library_builds_only_the_cards_near_the_window(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
    app.read_with(cx, |app, _| apply_scenario(app, Scenario::Extreme));
    let (_, window) = show(cx, |cx| LibraryView::new(app, cx));
    let card = |number: usize| format!("library.tile.github.com/generated/arrow-{number:05}");
    let seen = [0, 198, 199].map(|number| is_shown(window, &card(number)));
    assert_eq!(seen, [true, false, true]);
}

#[gpui::test]
async fn the_way_back_goes_to_the_page_before_or_to_discover(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
    let shown = app.clone();
    let (_, window) = show(cx, |cx| LibraryView::new(shown, cx));
    for (visited, back_to) in [
        (vec![Route::Library], Route::Home),
        (vec![Route::Downloads, Route::Library], Route::Downloads),
    ] {
        for page in visited {
            app.update(window, |app, cx| app.navigate(page, cx));
        }
        click(window, "library.back");
        let route = app.read_with(window, |app, _| app.route().clone());
        assert_eq!(route, back_to);
    }
}

#[gpui::test]
async fn the_page_follows_the_library_and_keeps_its_cards_while_nothing_changes(
    cx: &mut TestAppContext
) {
    let app = app_of_the_boards(cx).await;
    let shown = app.clone();
    let (view, window) = show(cx, |cx| LibraryView::new(shown, cx));
    let before = view.read_with(window, |view, _| view.model.clone());
    point_at(window, READY);
    let hovered = view.read_with(window, |view, _| view.model.clone());
    assert!(Rc::ptr_eq(&before, &hovered));
    app.read_with(window, |app, _| fill_library(app, 3));
    window.run_until_parked();
    assert_eq!(
        view.read_with(window, |view, _| view.model.counts[0]),
        (LibraryFilter::All, 3)
    );
}
