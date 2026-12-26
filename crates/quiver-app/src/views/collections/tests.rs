use gpui::{Entity, TestAppContext};
use quiver_state::core_api::Method;
use quiver_state::domain::ConnectionStatus;
use serde_json::json;

use super::*;
use crate::model::Route;
use crate::views::showing::{app_of_the_boards, click, show};
use crate::views::starting::testing::{core_app, wait_for};

#[gpui::test]
async fn a_collections_card_opens_its_page(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
    let shown = app.clone();
    let (_, window) = show(cx, |cx| CollectionsView::new(shown, cx));
    let id = "github.com/rabbyte/game-servers";
    click(window, &format!("collections.tile.{id}"));
    let route = app.read_with(window, |app, _| app.route().clone());
    assert_eq!(route, Route::Collection { id: id.into() });
}

const LIST: &str = "/v0/collection?followed=true";
const DETAIL: &str = "/v0/collection/github.com%2Fr%2Fgames";

fn shows_its_banner(
    view: &Entity<CollectionsView>,
    cx: &TestAppContext,
) -> bool {
    view.read_with(cx, |view, _| {
        let cards = view.page.cards.iter();
        cards.map(|card| card.banner.as_deref()).eq([Some("b.png")])
    })
}

#[gpui::test]
async fn the_pictures_of_a_collection_arrive_and_stay_when_the_list_is_read_again(
    cx: &mut TestAppContext
) {
    let (app, core) = core_app(cx).await;
    let services = app.update(cx, |app, _| {
        app.demo = false;
        app.services.clone()
    });
    let listed = json!([{"namespace": "github.com/r/games", "name": "Games", "followed": true}]);
    core.route(Method::Get, LIST, listed);
    let media = json!({"icon": "i.png", "banner": "b.png"});
    let detail = json!({"namespace": "github.com/r/games", "name": "Games", "media": media});
    core.route(Method::Get, DETAIL, detail);
    services.status.set_status(ConnectionStatus::Ready);
    let shown = app.clone();
    let (view, window) = show(cx, |cx| CollectionsView::new(shown, cx));
    wait_for(&view, window, |view| !view.page.cards.is_empty()).await;
    wait_for(&view, window, |view| view.page.cards[0].banner.is_some()).await;
    assert!(shows_its_banner(&view, window));
    let renamed = json!([{"namespace": "github.com/r/games", "name": "Play", "followed": true}]);
    core.route(Method::Get, LIST, renamed);
    core.route_error(Method::Get, DETAIL, 503, "not now");
    services.queries.invalidate(&followed_collections_key());
    wait_for(&view, window, |view| view.page.cards[0].name == "Play").await;
    assert!(shows_its_banner(&view, window));
    let media = json!({"banner": "new.png"});
    let detail = json!({"namespace": "github.com/r/games", "name": "Play", "media": media});
    core.route(Method::Get, DETAIL, detail);
    services.queries.invalidate(&followed_collections_key());
    wait_for(&view, window, |view| {
        view.page.cards[0].banner.as_deref() == Some("new.png")
    })
    .await;
}
