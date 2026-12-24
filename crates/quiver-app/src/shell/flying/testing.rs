use std::time::Duration;

use gpui::{px, size, Bounds, Entity, Pixels, TestAppContext, VisualTestContext};

use super::super::testing::{open, press, WIDTH};
use crate::model::{AppModel, Route};

pub(super) const CARD: &str = "library.tile.github.com/rabbyte/factorio";
pub(super) const BANNER: &str = "arrow.hero.banner";
pub(super) const PICTURE: &str = "flying-art";
pub(super) const OVERLAY: &str = "library.tile.github.com/rabbyte/factorio.overlay";
pub(super) const HOME_CARD: &str = "home.popular.tile.github.com/rabbyte/factorio";
pub(super) const POPULAR_CARD: &str = "recommended.tile.github.com/rabbyte/factorio";
pub(super) const SEARCH_CARD: &str = "search.tile.github.com/rabbyte/factorio";
pub(super) const FACTORIO: &str = "factorio";
pub(super) const TALL: f32 = 2400.0;
pub(super) const HALFWAY: Duration = Duration::from_millis(200);
pub(super) const OUTWARD: Duration = Duration::from_millis(460);
pub(super) const BACK: Duration = Duration::from_millis(400);

pub(super) fn draw_after(
    span: Duration,
    cx: &mut VisualTestContext,
) {
    cx.executor().advance_clock(span);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

pub(super) fn is_flying(
    app: &Entity<AppModel>,
    cx: &VisualTestContext,
) -> bool {
    app.read_with(cx, |app, _| app.flight.is_under_way())
}

pub(super) fn bounds(
    name: &'static str,
    cx: &mut VisualTestContext,
) -> Bounds<Pixels> {
    cx.debug_bounds(name).expect(name)
}

pub(super) fn is_whole(picture: Bounds<Pixels>) -> bool {
    let (width, height) = (picture.size.width, picture.size.height);
    (f32::from(width) - 2.0 * f32::from(height)).abs() < 1e-2
}

pub(super) async fn library(cx: &mut TestAppContext) -> (Entity<AppModel>, &mut VisualTestContext) {
    let (app, cx) = open(cx).await;
    app.update(cx, |app, cx| app.navigate(Route::Library, cx));
    draw_after(Duration::ZERO, cx);
    (app, cx)
}

pub(super) async fn pressed(cx: &mut TestAppContext) -> (Entity<AppModel>, &mut VisualTestContext) {
    let (app, cx) = library(cx).await;
    press(CARD, cx);
    draw_after(Duration::ZERO, cx);
    (app, cx)
}

pub(super) fn go_back(
    app: &Entity<AppModel>,
    cx: &mut VisualTestContext,
) {
    app.update(cx, |app, cx| app.back(cx));
    draw_after(Duration::ZERO, cx);
    draw_after(Duration::ZERO, cx);
}

pub(super) fn search() -> Route {
    Route::Search {
        query: FACTORIO.into(),
    }
}

pub(super) fn make_popular(app: &AppModel) {
    app.home.store().update(|home| {
        let shelves = home.data.iter_mut().flat_map(|home| &mut home.shelves);
        for shelf in shelves {
            shelf.arrows[1].namespace = "github.com/rabbyte/factorio".into();
        }
    });
}

pub(super) fn opened_from(
    page: Route,
    card: &'static str,
    app: &Entity<AppModel>,
    cx: &mut VisualTestContext,
) {
    cx.simulate_resize(size(px(WIDTH), px(TALL)));
    app.update(cx, |app, cx| {
        make_popular(app);
        app.navigate(page, cx);
    });
    draw_after(Duration::ZERO, cx);
    press(card, cx);
    assert!(is_flying(app, cx), "{card}");
    for span in [Duration::ZERO, Duration::ZERO, OUTWARD] {
        draw_after(span, cx);
    }
    assert!(!is_flying(app, cx), "{card}");
}

pub(super) fn is_on_the_page(
    card: &str,
    app: &Entity<AppModel>,
    cx: &VisualTestContext,
) -> bool {
    app.read_with(cx, |app, _| app.flight.place_of(card).is_some())
}
