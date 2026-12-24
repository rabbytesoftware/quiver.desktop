use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, point, px, Context, ElementId, ScrollDelta, ScrollWheelEvent, SharedString,
    TestAppContext, Window,
};
use quiver_ui::{CardGrid, ScrollArea, Tile, TileArt};

use crate::{focus_first, open};

const COUNT: usize = 400;
const COLUMNS: usize = 4;

fn card_id(number: usize) -> SharedString {
    format!("card-{number}").into()
}

#[derive(Default)]
struct Host {
    built: Rc<RefCell<BTreeSet<usize>>>,
    gone: usize,
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let (built, gone) = (self.built.clone(), self.gone);
        built.borrow_mut().clear();
        let height = |width| Tile::height(width, false);
        let grid = CardGrid::new(COUNT, COLUMNS, height, move |index, width, _, _| {
            built.borrow_mut().insert(index);
            let art = TileArt::new("DOOM", "id", "D", 20.0);
            Tile::new(card_id(index + gone), "doom", width, art).into_any_element()
        });
        let grid = grid
            .recognising(move |holder, index| *holder == ElementId::from(card_id(index + gone)));
        let area = ScrollArea::new("area").child(grid);
        div().w(px(1000.0)).h(px(600.0)).child(area)
    }
}

#[gpui::test]
fn a_long_list_builds_only_the_cards_near_the_window(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| Host::default());
    let built = host.read_with(cx, |host, _| host.built.borrow().clone());
    assert_eq!(built.first(), Some(&0));
    assert!(built.len() < COUNT / 10, "{} cards", built.len());
    let [first, second] = ["card-0", "card-4"].map(|card| cx.debug_bounds(card).unwrap());
    let pitch = Tile::height(f32::from(first.size.width), false) + 22.0;
    assert_eq!(second.top() - first.top(), px(pitch));
    assert_eq!(second.left(), first.left());
}

#[gpui::test]
fn the_keyboard_walks_down_the_list_and_the_page_follows(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| Host::default());
    focus_first(cx);
    for _ in 0..40 {
        cx.simulate_keystrokes("tab");
        cx.run_until_parked();
    }
    let built = host.read_with(cx, |host, _| host.built.borrow().clone());
    assert!(built.contains(&40), "{built:?}");
    assert!(!built.contains(&0), "{built:?}");
}

#[gpui::test]
fn a_card_that_is_scrolled_out_of_view_keeps_the_keyboard(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| Host::default());
    cx.update(|window, _| window.activate_window());
    focus_first(cx);
    cx.update(|window, _| window.focus_next());
    cx.run_until_parked();
    let card = cx.update(|window, cx| window.focused(cx));
    assert!(card.is_some());
    for (by, is_beyond) in [(-6000.0, true), (6000.0, false)] {
        cx.simulate_event(ScrollWheelEvent {
            position: point(px(500.0), px(300.0)),
            delta: ScrollDelta::Pixels(point(px(0.0), px(by))),
            ..ScrollWheelEvent::default()
        });
        cx.run_until_parked();
        let built = host.read_with(cx, |host, _| host.built.borrow().clone());
        assert_eq!(!built.contains(&(2 * COLUMNS)), is_beyond, "{built:?}");
        assert_eq!(cx.update(|window, cx| window.focused(cx)), card, "{by}");
        host.update(cx, |host, cx| {
            host.gone = 1;
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(cx.update(|window, cx| window.focused(cx)), card, "{by}");
    }
}
