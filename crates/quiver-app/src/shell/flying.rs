use gpui::{Context, MouseDownEvent, Window};

use super::AppShell;

impl AppShell {
    pub(super) fn end_the_flight(
        &mut self,
        _: &MouseDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let flight = &self.app.read(cx).flight;
        if !flight.is_under_way() {
            return;
        }
        flight.end();
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use gpui::{
        point, px, size, Bounds, Entity, Modifiers, MouseButton, Pixels, TestAppContext,
        VisualTestContext,
    };

    use quiver_state::core_api::{ApiResult, Method};
    use quiver_state::domain::{ArrowState, RuntimeUpdate};
    use quiver_state::queries::QueryState;
    use serde_json::json;
    use tokio::sync::Notify;

    use super::super::testing::{move_to, open, open_with, press, HEIGHT, WIDTH};
    use crate::model::{AppModel, OpenedCard, Route};
    use crate::views::search::session::session;
    use crate::views::starting::testing::core_app;

    const CARD: &str = "library.tile.github.com/rabbyte/factorio";
    const BANNER: &str = "arrow.hero.banner";
    const PICTURE: &str = "flying-art";
    const OVERLAY: &str = "library.tile.github.com/rabbyte/factorio.overlay";
    const HOME_CARD: &str = "home.popular.tile.github.com/rabbyte/factorio";
    const POPULAR_CARD: &str = "recommended.tile.github.com/rabbyte/factorio";
    const SEARCH_CARD: &str = "search.tile.github.com/rabbyte/factorio";
    const FACTORIO: &str = "factorio";
    const TALL: f32 = 2400.0;
    const HALFWAY: Duration = Duration::from_millis(200);
    const OUTWARD: Duration = Duration::from_millis(460);
    const BACK: Duration = Duration::from_millis(400);

    fn draw_after(
        span: Duration,
        cx: &mut VisualTestContext,
    ) {
        cx.executor().advance_clock(span);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }

    fn is_flying(
        app: &Entity<AppModel>,
        cx: &VisualTestContext,
    ) -> bool {
        app.read_with(cx, |app, _| app.flight.is_under_way())
    }

    fn bounds(
        name: &'static str,
        cx: &mut VisualTestContext,
    ) -> Bounds<Pixels> {
        cx.debug_bounds(name).expect(name)
    }

    fn is_whole(picture: Bounds<Pixels>) -> bool {
        let (width, height) = (picture.size.width, picture.size.height);
        (f32::from(width) - 2.0 * f32::from(height)).abs() < 1e-2
    }

    fn library(cx: &mut TestAppContext) -> (Entity<AppModel>, &mut VisualTestContext) {
        let (app, cx) = open(cx);
        app.update(cx, |app, cx| app.navigate(Route::Library, cx));
        draw_after(Duration::ZERO, cx);
        (app, cx)
    }

    fn pressed(cx: &mut TestAppContext) -> (Entity<AppModel>, &mut VisualTestContext) {
        let (app, cx) = library(cx);
        press(CARD, cx);
        draw_after(Duration::ZERO, cx);
        (app, cx)
    }

    fn go_back(
        app: &Entity<AppModel>,
        cx: &mut VisualTestContext,
    ) {
        app.update(cx, |app, cx| app.back(cx));
        draw_after(Duration::ZERO, cx);
        draw_after(Duration::ZERO, cx);
    }

    #[gpui::test]
    fn a_pressed_card_grows_whole_into_the_banner_of_its_page(cx: &mut TestAppContext) {
        let (app, cx) = library(cx);
        let card = bounds(CARD, cx);
        press(CARD, cx);
        assert!(is_flying(&app, cx));
        draw_after(Duration::ZERO, cx);
        let begun = bounds(PICTURE, cx);
        assert_eq!((begun.left(), begun.right()), (card.left(), card.right()));
        draw_after(HALFWAY, cx);
        let (halfway, banner) = (bounds(PICTURE, cx), bounds(BANNER, cx));
        assert!(begun.size.width < halfway.size.width);
        assert!(halfway.size.width < banner.size.width);
        assert!([begun, halfway, banner].map(is_whole) == [true; 3]);
        draw_after(OUTWARD - HALFWAY, cx);
        assert!(!is_flying(&app, cx));
    }

    #[gpui::test]
    fn going_back_returns_the_picture_to_its_card(cx: &mut TestAppContext) {
        let (app, cx) = pressed(cx);
        draw_after(OUTWARD, cx);
        let banner = bounds(BANNER, cx);
        go_back(&app, cx);
        assert_eq!(bounds(PICTURE, cx), banner);
        draw_after(HALFWAY, cx);
        assert!(is_flying(&app, cx));
        draw_after(BACK - HALFWAY, cx);
        assert!(!is_flying(&app, cx));
        assert_eq!(
            app.read_with(cx, |app, _| app.route().clone()),
            Route::Library
        );
    }

    #[gpui::test]
    fn what_a_card_shows_by_now_flies_back_with_its_picture(cx: &mut TestAppContext) {
        let (app, cx) = pressed(cx);
        draw_after(OUTWARD, cx);
        move_to(0.0, 0.0, cx);
        app.read_with(cx, |app, _| {
            app.services.arrows.apply_runtime_update(RuntimeUpdate {
                namespace: "github.com/rabbyte/factorio".into(),
                state: ArrowState::Running,
                ..RuntimeUpdate::default()
            });
        });
        cx.run_until_parked();
        go_back(&app, cx);
        assert_eq!(bounds(OVERLAY, cx), bounds(PICTURE, cx));
        draw_after(HALFWAY, cx);
        assert_eq!(bounds(OVERLAY, cx), bounds(PICTURE, cx));
        draw_after(BACK - HALFWAY, cx);
        assert!(!is_flying(&app, cx));
        let (overlay, card) = (bounds(OVERLAY, cx), bounds(CARD, cx));
        assert_eq!(
            (overlay.origin, overlay.size.width),
            (card.origin, card.size.width)
        );
        assert!(is_whole(overlay));
    }

    #[gpui::test]
    fn a_card_that_is_no_longer_on_the_screen_gets_nothing_back(cx: &mut TestAppContext) {
        const TOO_LOW_FOR_THE_CARD: f32 = 150.0;
        let (app, cx) = pressed(cx);
        draw_after(OUTWARD, cx);
        cx.simulate_resize(size(px(WIDTH), px(TOO_LOW_FOR_THE_CARD)));
        go_back(&app, cx);
        assert!(!is_flying(&app, cx));
    }

    #[gpui::test]
    fn a_press_a_resize_and_another_page_end_the_flight(cx: &mut TestAppContext) {
        type Interruption = fn(&Entity<AppModel>, &mut VisualTestContext);
        let ends: [(&str, Interruption); 3] = [
            ("a press", |_, cx| {
                let edge = bounds("page", cx).bottom_right() - point(px(2.0), px(2.0));
                cx.simulate_mouse_down(edge, MouseButton::Left, Modifiers::none());
            }),
            ("a resize", |_, cx| {
                cx.simulate_resize(size(px(WIDTH - 100.0), px(HEIGHT)));
            }),
            ("another page", |app, cx| {
                app.update(cx, |app, cx| app.navigate(Route::Downloads, cx));
            }),
        ];
        for (name, end) in ends {
            let (app, window) = pressed(cx);
            draw_after(HALFWAY, window);
            assert!(is_flying(&app, window), "{name}");
            end(&app, window);
            window.run_until_parked();
            assert!(!is_flying(&app, window), "{name}");
        }
    }

    #[gpui::test]
    fn a_page_without_a_banner_is_only_shown(cx: &mut TestAppContext) {
        let (app, cx) = library(cx);
        let nowhere = OpenedCard::example("github.com/acme/gone", CARD);
        let takes_off = app.read_with(cx, |app, _| app.flight.place_of(CARD).is_some());
        assert!(takes_off);
        app.update(cx, |app, cx| app.open_card(nowhere, cx));
        draw_after(Duration::ZERO, cx);
        assert!(!is_flying(&app, cx));
    }

    #[gpui::test]
    fn a_page_opened_without_its_card_has_no_flight(cx: &mut TestAppContext) {
        let (app, cx) = library(cx);
        move_to(0.0, 0.0, cx);
        app.update(cx, |app, cx| {
            app.navigate(Route::arrow("github.com/rabbyte/factorio"), cx);
        });
        assert!(!is_flying(&app, cx));
        go_back(&app, cx);
        assert!(!is_flying(&app, cx));
    }

    fn search() -> Route {
        Route::Search {
            query: FACTORIO.into(),
        }
    }

    fn make_popular(app: &AppModel) {
        app.home.store().update(|home| {
            let shelves = home.data.iter_mut().flat_map(|home| &mut home.shelves);
            for shelf in shelves {
                shelf.arrows[1].namespace = "github.com/rabbyte/factorio".into();
            }
        });
    }

    fn opened_from(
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

    fn is_on_the_page(
        card: &str,
        app: &Entity<AppModel>,
        cx: &VisualTestContext,
    ) -> bool {
        app.read_with(cx, |app, _| app.flight.place_of(card).is_some())
    }

    #[gpui::test]
    fn a_picture_returns_to_every_list_that_is_there(cx: &mut TestAppContext) {
        for (page, card) in [
            (Route::Home, HOME_CARD),
            (Route::Library, CARD),
            (Route::Recommended, POPULAR_CARD),
            (search(), SEARCH_CARD),
        ] {
            let (app, window) = open(cx);
            opened_from(page, card, &app, window);
            go_back(&app, window);
            assert!(is_flying(&app, window), "{card}");
            draw_after(BACK, window);
            assert!(!is_flying(&app, window), "{card}");
            assert!(is_on_the_page(card, &app, window), "{card}");
        }
    }

    #[gpui::test]
    fn a_list_that_still_loads_gets_no_picture_and_none_once_it_is_there(cx: &mut TestAppContext) {
        for (page, card) in [
            (Route::Home, HOME_CARD),
            (Route::Library, CARD),
            (Route::Recommended, POPULAR_CARD),
        ] {
            let (app, window) = open(cx);
            opened_from(page, card, &app, window);
            app.update(window, |app, cx| {
                app.services.arrows.reset();
                app.home.store().set(QueryState {
                    loading: true,
                    ..QueryState::default()
                });
                app.back(cx);
            });
            draw_after(Duration::ZERO, window);
            let seen = (is_flying(&app, window), is_on_the_page(card, &app, window));
            assert_eq!(seen, (false, false), "{card}");
            app.read_with(window, |app, _| {
                crate::demo::seed(app);
                make_popular(app);
            });
            draw_after(Duration::ZERO, window);
            let seen = (is_flying(&app, window), is_on_the_page(card, &app, window));
            assert_eq!(seen, (false, true), "{card}");
        }
    }

    #[gpui::test]
    async fn a_search_that_is_asked_again_gets_no_picture(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx).await;
        app.read_with(cx, |app, _| crate::demo::seed(app));
        let (app, cx) = open_with(app, cx);
        opened_from(search(), SEARCH_CARD, &app, cx);
        let answer = Arc::new(Notify::new());
        let held = answer.clone();
        let os = quiver_platform::platform_key().replace('/', "%2F");
        let asked = format!("/v0/search?q={FACTORIO}&limit=100&os={os}");
        core.route_fn(Method::Get, &asked, move |_| {
            let held = held.clone();
            async move {
                held.notified().await;
                let found = json!({"namespace": "github.com/rabbyte/factorio", "name": "Factorio"});
                let data = Some(json!([found]));
                Ok(ApiResult { status: 200, data })
            }
        });
        app.update(cx, |app, cx| {
            app.demo = false;
            app.back(cx);
        });
        draw_after(Duration::ZERO, cx);
        let is_there = |cx: &VisualTestContext| is_on_the_page(SEARCH_CARD, &app, cx);
        assert_eq!((is_flying(&app, cx), is_there(cx)), (false, false));
        let results = cx.update(|_, cx| session(cx)).store.store().clone();
        let mut changes = results.subscribe();
        answer.notify_one();
        while results.read(|search| search.local.is_empty()) {
            changes.changed().await.unwrap();
        }
        draw_after(Duration::ZERO, cx);
        draw_after(Duration::ZERO, cx);
        assert_eq!((is_flying(&app, cx), is_there(cx)), (false, true));
    }
}
