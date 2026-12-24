use gpui::TestAppContext;

use super::*;
use crate::views::showing::{app_of_the_boards, click, is_shown, show};

const GAMES: &str = "github.com/rabbyte/game-servers";

fn page() -> Route {
    Route::Collection { id: GAMES.into() }
}

#[gpui::test]
fn a_collection_names_its_banner_once_it_is_read(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    app.update(cx, |app, cx| app.navigate(page(), cx));
    assert_eq!(app.read_with(cx, |app, _| app.named_art()), None);
    let _view = cx.new(|cx| CollectionView::new(app.clone(), GAMES.into(), cx));
    cx.run_until_parked();
    let named = app.read_with(cx, |app, _| app.named_art());
    assert_eq!(named, Some(NamedArt::of_collection(GAMES, Some("demo"))));
}

#[gpui::test]
fn a_member_that_did_not_resolve_keeps_its_place_among_the_cards(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    let shown = app.clone();
    let (_, window) = show(cx, |cx| CollectionView::new(shown, GAMES.into(), cx));
    for cell in [
        "collection.tile.github.com/rabbyte/minecraft",
        "collection.unresolved.github.com/rabbyte/ark-survival",
    ] {
        let is_there = is_shown(window, cell)
            || is_shown(window, &format!("{cell}@v1.21.4"))
            || is_shown(window, &format!("{cell}@v3.1.0"));
        assert!(is_there, "{cell}");
    }
}

#[gpui::test]
async fn follow_flips_and_says_so(cx: &mut TestAppContext) {
    let (app, core) = crate::views::starting::testing::core_app(cx);
    let shown = app.clone();
    let (view, window) = show(cx, |cx| CollectionView::new(shown, GAMES.into(), cx));
    let follow = "/v0/collection/github.com%2Frabbyte%2Fgame-servers/follow";
    core.route_status(quiver_state::core_api::Method::Delete, follow, 204, None);
    click(window, "collection.follow");
    crate::views::starting::testing::wait_for(&app, window, |app| app.toast().is_some()).await;
    let toast = app.read_with(window, |app, _| app.toast());
    assert_eq!(toast, Some("Unfollowed Game Servers".into()));
    let is_followed = view.read_with(window, |view, _| {
        view.detail.snapshot().data.map(|read| read.item.followed)
    });
    assert_eq!(is_followed, Some(false));
}
