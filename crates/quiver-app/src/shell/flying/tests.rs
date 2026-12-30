use std::time::Duration;

use gpui::{point, px, size, Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext};
use quiver_ui::WantedMotion;

use super::super::testing::{move_to, press, HEIGHT, WIDTH};
use super::testing::*;
use crate::model::{AppModel, OpenedCard, Route};

const BANNER_PLACE: &str = "arrow.hero:github.com/rabbyte/factorio";

#[gpui::test]
async fn a_pressed_card_grows_whole_into_the_banner_of_its_page(cx: &mut TestAppContext) {
    let (app, cx) = library(cx).await;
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
async fn a_press_a_resize_and_another_page_end_the_flight(cx: &mut TestAppContext) {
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
        let (app, window) = pressed(cx).await;
        draw_after(HALFWAY, window);
        assert!(is_flying(&app, window), "{name}");
        end(&app, window);
        window.run_until_parked();
        assert!(!is_flying(&app, window), "{name}");
    }
}

#[gpui::test]
async fn a_page_without_a_banner_is_only_shown(cx: &mut TestAppContext) {
    let (app, cx) = library(cx).await;
    let nowhere = OpenedCard::example("github.com/acme/gone", CARD);
    let takes_off = app.read_with(cx, |app, _| app.flight.place_of(CARD).is_some());
    assert!(takes_off);
    app.update(cx, |app, cx| app.open_card(nowhere, cx));
    draw_after(Duration::ZERO, cx);
    assert!(!is_flying(&app, cx));
}

#[gpui::test]
async fn a_page_reached_without_a_card_is_only_shown_and_flies_home_too(cx: &mut TestAppContext) {
    let (app, cx) = library(cx).await;
    move_to(0.0, 0.0, cx);
    app.update(cx, |app, cx| {
        app.navigate(Route::arrow("github.com/rabbyte/factorio"), cx);
    });
    assert!(!is_flying(&app, cx));
    draw_after(Duration::ZERO, cx);
    let banner = bounds(BANNER, cx);
    go_back(&app, cx);
    assert!(is_flying(&app, cx));
    assert_eq!(bounds(PICTURE, cx), banner);
}

#[gpui::test]
async fn no_card_flies_while_the_first_launch_covers_the_window(cx: &mut TestAppContext) {
    let (app, cx) = library(cx).await;
    let card = OpenedCard::example("github.com/rabbyte/factorio", CARD);
    assert!(is_on_the_page(CARD, &app, cx));
    app.update(cx, |app, cx| {
        app.begin_first_launch();
        app.open_card(card, cx);
        assert!(!app.flight.is_under_way());
        assert_eq!(app.route(), &Route::FirstLaunch);
    });
}

#[gpui::test]
async fn a_card_only_opens_its_page_when_less_motion_is_wanted(cx: &mut TestAppContext) {
    let (app, cx) = library(cx).await;
    cx.update(|_, cx| WantedMotion::Reduced.install(cx));
    cx.run_until_parked();
    press(CARD, cx);
    assert!(!is_flying(&app, cx));
    assert!(is_on_the_page(BANNER_PLACE, &app, cx));
    app.update(cx, |app, cx| app.back(cx));
    draw_after(Duration::ZERO, cx);
    assert!(!is_flying(&app, cx));
    assert!(is_on_the_page(CARD, &app, cx));
}
