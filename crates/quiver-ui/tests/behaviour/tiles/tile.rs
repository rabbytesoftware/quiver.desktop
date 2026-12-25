use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, Context, Modifiers, TestAppContext, VisualTestContext, Window};
use quiver_ui::{ArrowIcon, Badge, Tile, TileAction, TileArt, TileStrip};

use crate::{centre, focus_first, open, tap};

const WIDTH: f32 = 288.0;

struct Host {
    started: Rc<Cell<usize>>,
    opened: Rc<Cell<usize>>,
    label: &'static str,
}

impl Host {
    fn new() -> Self {
        Self {
            started: Rc::default(),
            opened: Rc::default(),
            label: "Start",
        }
    }
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let (started, opened) = (self.started.clone(), self.opened.clone());
        let art = TileArt::new("DOOM", "id", "D", 20.0)
            .banner(Some("file:///nonexistent/banner.png".into()));
        let start = TileAction::new("tile-action", self.label, move |_, _, _| {
            started.set(started.get() + 1)
        });
        div().p(px(40.)).child(
            Tile::new("tile", "github.com/x/doom", WIDTH, art)
                .strip(TileStrip::new(ArrowIcon::new("D", 20.0), "1.0.0"))
                .actions([start])
                .on_click(move |_, _, _| opened.set(opened.get() + 1)),
        )
    }
}

fn point_at_the_tile(cx: &mut VisualTestContext) {
    let tile = centre(cx, "tile");
    cx.simulate_mouse_move(tile, None, Modifiers::none());
}

#[gpui::test]
fn a_banner_that_cannot_be_loaded_shows_the_drawn_art_two_by_one(cx: &mut TestAppContext) {
    let (_host, cx) = open(cx, |_, _| Host::new());
    for _ in 0..2 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
    let drawn = cx.debug_bounds("tile-drawn").expect("the drawn art");
    assert_eq!(drawn.size, gpui::size(px(WIDTH), px(WIDTH / 2.0)));
}

#[gpui::test]
fn the_action_appears_under_the_pointer_and_does_not_open_the_arrow(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| Host::new());
    assert!(cx.debug_bounds("tile-action").is_none());
    point_at_the_tile(cx);
    let action = centre(cx, "tile-action");
    cx.simulate_click(action, Modifiers::none());
    let clicks = host.read_with(cx, |host, _| (host.started.get(), host.opened.get()));
    assert_eq!(clicks, (1, 0));
}

#[gpui::test]
fn a_click_on_the_art_opens_the_arrow(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| Host::new());
    let tile = centre(cx, "tile");
    cx.simulate_click(tile, Modifiers::none());
    let clicks = host.read_with(cx, |host, _| (host.started.get(), host.opened.get()));
    assert_eq!(clicks, (0, 1));
}

#[gpui::test]
fn the_keyboard_opens_the_arrow_and_then_reaches_its_action(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| Host::new());
    focus_first(cx);
    assert!(
        cx.debug_bounds("tile-action").is_some(),
        "the card is lifted"
    );
    tap(cx, "enter");
    cx.simulate_keystrokes("tab");
    tap(cx, "enter");
    let clicks = host.read_with(cx, |host, _| (host.started.get(), host.opened.get()));
    assert_eq!(clicks, (1, 1));
}

#[gpui::test]
fn an_action_that_turned_into_another_is_one_tab_away(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| Host::new());
    cx.update(|window, _| window.activate_window());
    focus_first(cx);
    cx.update(|window, _| window.focus_next());
    cx.run_until_parked();
    host.update(cx, |host, cx| {
        host.label = "Stop";
        cx.notify();
    });
    cx.run_until_parked();
    let pressed = |cx: &mut VisualTestContext| {
        tap(cx, "enter");
        host.read_with(cx, |host, _| (host.started.get(), host.opened.get()))
    };
    assert_eq!(pressed(cx), (0, 0));
    assert_eq!(pressed(cx), (0, 0));
    cx.simulate_keystrokes("tab");
    assert_eq!(pressed(cx), (1, 0));
}

struct Badged(&'static str);

impl Render for Badged {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let art = TileArt::new("DOOM", "id", "D", 20.0);
        let badge = Badge::new(self.0);
        let tile = Tile::new("tile", "github.com/x/doom", WIDTH, art).badge(Some(badge));
        div().p(px(40.)).child(tile)
    }
}

#[gpui::test]
fn a_long_badge_is_cut_before_the_icon_and_stands_in_the_corner_like_a_short_one(
    cx: &mut TestAppContext
) {
    const LONG: &str = "Waiting for An Application With Quite A Long Name Indeed to close";
    let [short, long] = ["Running", LONG].map(|label| {
        let (_, cx) = open(cx, move |_, _| Badged(label));
        ["badge", "drawn-mark"].map(|part| cx.debug_bounds(part).unwrap())
    });
    let ([short, _], [long, mark]) = (short, long);
    assert_eq!(short.top_right(), long.top_right());
    assert_eq!(short.size.height, long.size.height);
    assert_eq!(long.left(), mark.right() + px(6.0));
    assert!(short.size.width < px(WIDTH / 2.0));
}
