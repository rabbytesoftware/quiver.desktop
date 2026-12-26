use std::future::pending;

use gpui::http_client::{AsyncBody, FakeHttpClient, Response};
use gpui::{Entity, TestAppContext, VisualTestContext};
use quiver_state::domain::{Home, HomeShelf, SearchEntry};
use quiver_theme::art::Surface;
use quiver_theme::{Color, Mode, Tint};

use super::HomeView;
use crate::demo::testing::demo_app;
use crate::model::{AppModel, Route};
use crate::shell::AppShell;
use crate::window::testing::{rooted, wear};

const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const GREY: [u8; 3] = [128, 128, 128];
const ENDLESS: &str = "http://pictures.example/endless";

fn address([red, green, blue]: [u8; 3]) -> String {
    format!("http://pictures.example/{red:02x}{green:02x}{blue:02x}")
}

fn serve_pictures(cx: &mut TestAppContext) {
    let client = FakeHttpClient::create(|request| async move {
        let asked = request.uri().to_string();
        if asked == ENDLESS {
            return pending().await;
        }
        let ink = asked.rsplit('/').next().unwrap_or_default();
        let picture = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 10"><rect width="20" height="10" fill="#{ink}"/></svg>"##
        );
        Ok(Response::new(AsyncBody::from(picture)))
    });
    cx.update(|cx| cx.set_http_client(client));
}

fn feature(
    app: &Entity<AppModel>,
    [banner, icon]: [Option<String>; 2],
    cx: &mut TestAppContext,
) {
    let featured = SearchEntry {
        namespace: "github.com/pictures/featured".into(),
        name: "Featured".into(),
        banner,
        icon,
        ..SearchEntry::default()
    };
    let shelf = HomeShelf {
        id: "popular".into(),
        title: "Popular".into(),
        refreshed_at: None,
        arrows: vec![featured],
    };
    let home = Home {
        shelves: vec![shelf],
        refreshing: true,
    };
    app.read_with(cx, |app, _| {
        app.home.store().update(|read| read.data = Some(home));
    });
    cx.run_until_parked();
}

async fn in_the_library(
    cx: &mut TestAppContext
) -> (Entity<AppModel>, Entity<AppShell>, &mut VisualTestContext) {
    serve_pictures(cx);
    let app = demo_app(cx).await;
    app.update(cx, |app, cx| app.navigate(Route::Library, cx));
    cx.update(|cx| wear(cx, Mode::Light));
    let model = app.clone();
    let (shell, cx) = rooted(cx, |window, cx| AppShell::new(model, window, cx));
    cx.run_until_parked();
    (app, shell, cx)
}

fn go_to_discover(
    app: &Entity<AppModel>,
    cx: &mut VisualTestContext,
) {
    app.update(cx, |app, cx| app.navigate(Route::Home, cx));
    cx.run_until_parked();
}

fn colors(
    app: &Entity<AppModel>,
    shell: &Entity<AppShell>,
    cx: &VisualTestContext,
) -> (Tint, Option<Surface>) {
    let page = shell.read_with(cx, |shell, _| shell.shown::<HomeView>());
    let banner = page.unwrap().read_with(cx, |page, _| page.banner.clone());
    let tint = app.read_with(cx, |app, _| app.theme.tint());
    (tint, banner.read_with(cx, |banner, _| banner.surface()))
}

fn both_in(color: [u8; 3]) -> (Tint, Option<Surface>) {
    let color = Color::from_bytes(color);
    (Tint::of(color), Some(Surface::flat(color)))
}

#[gpui::test]
async fn the_first_visit_has_the_colour_of_the_featured_arrow(cx: &mut TestAppContext) {
    let (app, shell, cx) = in_the_library(cx).await;
    feature(&app, [RED, GREY].map(|ink| Some(address(ink))), cx);
    go_to_discover(&app, cx);
    assert_eq!(colors(&app, &shell, cx), both_in(RED));
}

#[gpui::test]
async fn an_arrow_without_colour_drains_the_page_on_the_first_visit(cx: &mut TestAppContext) {
    let (app, shell, cx) = in_the_library(cx).await;
    let before = app.read_with(cx, |app, _| app.theme.tint());
    feature(&app, [None, Some(address(GREY))], cx);
    go_to_discover(&app, cx);
    assert_eq!(colors(&app, &shell, cx), (before.drained(), None));
}

#[gpui::test]
async fn the_colour_follows_the_featured_arrow_while_the_page_is_open(cx: &mut TestAppContext) {
    let (app, shell, cx) = in_the_library(cx).await;
    app.read_with(cx, |app, _| {
        app.home.store().update(|read| read.data = None);
    });
    go_to_discover(&app, cx);
    for ink in [RED, BLUE, RED] {
        feature(&app, [Some(address(ink)), Some(address(GREY))], cx);
        assert_eq!(colors(&app, &shell, cx), both_in(ink));
    }
}

#[gpui::test]
async fn an_icon_on_its_way_keeps_no_colour_back(cx: &mut TestAppContext) {
    let (app, shell, cx) = in_the_library(cx).await;
    feature(&app, [Some(address(RED)), Some(ENDLESS.into())], cx);
    go_to_discover(&app, cx);
    assert_eq!(colors(&app, &shell, cx), both_in(RED));
}
