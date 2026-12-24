use gpui::prelude::*;
use gpui::{div, px, Context, Modifiers, TestAppContext, Window};
use quiver_ui::{FilterRow, IconName, NavRow, SectionHeader, UnloadedTile, WordButton};

use crate::{centre, focus_first, open, tap};

const EVERY: [&str; 6] = ["filter", "nav", "nav-on", "word", "unloaded", "link"];

#[derive(Default)]
struct Host {
    presses: Vec<&'static str>,
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let host = cx.entity();
        let [filter, nav, chosen, word, unloaded, link] = EVERY.map(|name| {
            let host = host.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
                host.update(cx, |host, _| host.presses.push(name));
            }
        });
        div()
            .w(px(400.0))
            .child(FilterRow::new("filter", "game", 12, filter).selected(true))
            .child(NavRow::new("nav", IconName::Gear, "General", nav))
            .child(NavRow::new("nav-on", IconName::Cpu, "Engine", chosen).selected(true))
            .child(div().flex().child(WordButton::new("word", "Clear", word)))
            .child(UnloadedTile::new(
                "unloaded",
                300.0,
                "ark",
                "Couldn't be loaded",
                "Retry",
                unloaded,
            ))
            .child(SectionHeader::new("header", "Popular").link("View all", "link", link))
    }
}

#[gpui::test]
fn each_is_pressed_with_the_pointer_and_with_the_keyboard(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| Host::default());
    for name in EVERY {
        let at = centre(cx, name);
        cx.simulate_click(at, Modifiers::none());
    }
    focus_first(cx);
    for _ in EVERY {
        tap(cx, "enter");
        cx.simulate_keystrokes("tab");
    }
    let presses = host.read_with(cx, |host, _| host.presses.clone());
    assert_eq!(presses, [EVERY, EVERY].concat());
}

#[gpui::test]
fn an_unloaded_tile_is_twice_as_wide_as_high(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |_, _| Host::default());
    let size = cx.debug_bounds("unloaded").unwrap().size;
    assert_eq!((size.width, size.height), (px(300.0), px(150.0)));
}
