use gpui::TestAppContext;

use super::*;
use crate::views::showing::app_of_the_boards;

pub(super) const GAMES: &str = "github.com/rabbyte/game-servers";

fn page() -> Route {
    Route::Collection { id: GAMES.into() }
}

#[gpui::test]
async fn a_collection_names_its_banner_once_it_is_read(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
    app.update(cx, |app, cx| app.navigate(page(), cx));
    assert_eq!(app.read_with(cx, |app, _| app.named_art()), None);
    let _view = cx.new(|cx| CollectionView::new(app.clone(), GAMES.into(), cx));
    cx.run_until_parked();
    let named = app.read_with(cx, |app, _| app.named_art());
    assert_eq!(
        named,
        Some(NamedArt::of_collection(GAMES, [Some("demo"), None]))
    );
}

#[gpui::test]
async fn a_collection_names_its_icon_beside_its_banner(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
    app.update(cx, |app, cx| app.navigate(page(), cx));
    let view = cx.new(|cx| CollectionView::new(app.clone(), GAMES.into(), cx));
    cx.run_until_parked();
    view.update(cx, |view, cx| {
        view.detail.store().update(|read| {
            read.data.as_mut().unwrap().media.icon = Some("small".into());
        });
        view.refresh(cx);
    });
    let named = app.read_with(cx, |app, _| app.named_art());
    let pictures = [Some("demo"), Some("small")];
    assert_eq!(named, Some(NamedArt::of_collection(GAMES, pictures)));
}
