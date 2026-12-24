use gpui::TestAppContext;

use super::*;
use crate::model::Route;
use crate::views::showing::{app_of_the_boards, click, show};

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
