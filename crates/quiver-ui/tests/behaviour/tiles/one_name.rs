use std::future::pending;

use gpui::http_client::{AsyncBody, FakeHttpClient, Response, StatusCode};
use gpui::prelude::*;
use gpui::{div, px, Context, Modifiers, SharedString, TestAppContext, VisualTestContext, Window};
use quiver_theme::art::Surface;
use quiver_theme::Oklch;
use quiver_ui::{ArtHeader, LargeCard, LargeCardFit, Tile, TileArt};

use crate::open;
use crate::photo::PNG;

const LOADING: &str = "http://pictures.example/loading.png";
const FAILING: &str = "http://pictures.example/failing.png";
const THERE: &str = "http://pictures.example/there.png";
const WIDTH: f32 = 288.0;
const PAGE: f32 = 1000.0;
const HEADER: f32 = 240.0;

type Build = fn(TileArt) -> gpui::AnyElement;

const CARD: Build = |art| Tile::new("card", "github.com/id/doom", WIDTH, art).into_any_element();
const LARGE: Build = |art| {
    let fit = LargeCardFit::page(PAGE);
    LargeCard::new("card", fit, art, None).into_any_element()
};
const MEASURED: Build = |art| {
    let fit = LargeCardFit::page(PAGE);
    let surface = Surface::flat(Oklch::new(0.5, 0.1, 20.0).to_color());
    LargeCard::new("card", fit, art, Some(surface)).into_any_element()
};
const DIALOG: Build = |art| ArtHeader::new(HEADER, art, None).into_any_element();

struct Host {
    banner: Option<SharedString>,
    build: Build,
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let art = TileArt::new("DOOM", "id", "D", 20.0).banner(self.banner.clone());
        div().w(px(PAGE)).child((self.build)(art))
    }
}

fn serve_pictures(cx: &mut TestAppContext) {
    let client = FakeHttpClient::create(|request| async move {
        let asked = request.uri().to_string();
        if asked == LOADING {
            return pending().await;
        }
        let (status, bytes) = match asked == THERE {
            true => (StatusCode::OK, PNG.to_vec()),
            false => (StatusCode::NOT_FOUND, Vec::new()),
        };
        Ok(Response::builder()
            .status(status)
            .body(AsyncBody::from(bytes))?)
    });
    cx.update(|cx| cx.set_http_client(client));
}

fn window_with<'a>(
    banner: Option<&'static str>,
    build: Build,
    cx: &'a mut TestAppContext,
) -> &'a mut VisualTestContext {
    let banner = banner.map(SharedString::from);
    let (_, cx) = open(cx, move |_, _| Host { banner, build });
    for _ in 0..3 {
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
    }
    cx.run_until_parked();
    cx
}

fn is_there<const N: usize>(
    parts: [&'static str; N],
    banner: Option<&'static str>,
    build: Build,
    cx: &mut TestAppContext,
) -> [bool; N] {
    window_with(banner, build, cx);
    let fresh = window_with(banner, build, cx);
    parts.map(|part| fresh.debug_bounds(part).is_some())
}

#[gpui::test]
fn a_card_wears_the_name_of_its_look_and_none_while_its_banner_loads(cx: &mut TestAppContext) {
    const PARTS: [&str; 4] = [
        "tile-drawn",
        "tile-drawn-title",
        "tile-banner-title",
        "tile-awaited",
    ];
    serve_pictures(cx);
    for (banner, expected) in [
        (None, [true, true, false, false]),
        (Some(LOADING), [false, false, false, true]),
        (Some(FAILING), [true, true, false, false]),
        (Some(THERE), [false, false, true, false]),
    ] {
        assert_eq!(is_there(PARTS, banner, CARD, cx), expected, "{banner:?}");
    }
}

#[gpui::test]
fn a_large_card_and_a_header_have_dots_as_long_as_their_art_is_drawn(cx: &mut TestAppContext) {
    const PARTS: [&str; 2] = ["large-art-drawn", "large-ground-dots"];
    serve_pictures(cx);
    for build in [LARGE, MEASURED, DIALOG] {
        for (banner, is_drawn) in [
            (None, true),
            (Some(LOADING), true),
            (Some(FAILING), true),
            (Some(THERE), false),
        ] {
            let shown = is_there(PARTS, banner, build, cx);
            assert_eq!(shown, [is_drawn, is_drawn], "{banner:?}");
        }
    }
}

#[gpui::test]
fn nothing_moves_when_the_banner_comes(cx: &mut TestAppContext) {
    serve_pictures(cx);
    for build in [CARD, LARGE] {
        let [drawn, loading, failing, there] = [None, Some(LOADING), Some(FAILING), Some(THERE)]
            .map(|banner| {
                let window = window_with(banner, build, cx);
                window.debug_bounds("card").unwrap()
            });
        assert_eq!([loading, failing, there], [drawn; 3]);
    }
}

struct Narrow(f32);

impl Render for Narrow {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let art = TileArt::new("DOOM", "id", "D", 20.0);
        Tile::new("narrow", "github.com/a-long-publisher/doom", self.0, art)
    }
}

#[gpui::test]
fn icon_name_and_owner_stand_apart_on_the_narrowest_cards(cx: &mut TestAppContext) {
    for width in [240.0, 190.0, 170.0, 130.0] {
        for is_pointed_at in [false, true] {
            let (_, cx) = open(cx, move |_, _| Narrow(width));
            let card = cx.debug_bounds("narrow").expect("the card");
            if is_pointed_at {
                cx.simulate_mouse_move(card.center(), None, Modifiers::none());
                cx.run_until_parked();
            }
            let place = |name, cx: &mut VisualTestContext| cx.debug_bounds(name);
            let name = place("tile-drawn-name", cx).expect("the name");
            if let Some(mark) = place("drawn-mark", cx) {
                assert!(mark.bottom() <= name.top(), "{width} {is_pointed_at}");
            }
            if let Some(line) = place("tile-drawn-line", cx) {
                assert!(name.bottom() <= line.top(), "{width} {is_pointed_at}");
            }
        }
    }
}
