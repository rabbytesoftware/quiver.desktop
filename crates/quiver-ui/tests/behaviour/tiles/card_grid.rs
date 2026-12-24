mod two_grids;

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, point, px, Context, ElementId, ScrollDelta, ScrollWheelEvent, SharedString,
    TestAppContext, VisualTestContext, Window,
};
use quiver_ui::{is_the_holder, CardGrid, ScrollArea, Tile, TileArt, UnloadedTile};

use self::two_grids::{id_in, TwoGrids};
use crate::{focus_first, open};

const COUNT: usize = 400;
const COLUMNS: usize = 4;
const UNLOADED: usize = 2;

fn card_id(number: usize) -> SharedString {
    format!("card-{number}").into()
}

struct Host {
    built: Rc<RefCell<BTreeSet<usize>>>,
    cards: Rc<Vec<usize>>,
}

impl Default for Host {
    fn default() -> Self {
        Self {
            built: Rc::default(),
            cards: Rc::new((0..COUNT).collect()),
        }
    }
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let (built, cards) = (self.built.clone(), self.cards.clone());
        let own = cards.clone();
        built.borrow_mut().clear();
        let height = |width| Tile::height(width, false);
        let grid = CardGrid::new(cards.len(), COLUMNS, height, move |index, width, _, _| {
            built.borrow_mut().insert(index);
            let id = card_id(cards[index]);
            if cards[index] == UNLOADED {
                let tile =
                    UnloadedTile::new(id, width, "DOOM", "Not loaded", "Retry", |_, _, _| {});
                return tile.into_any_element();
            }
            let art = TileArt::new("DOOM", "id", "D", 20.0);
            Tile::new(id, "doom", width, art).into_any_element()
        });
        let grid =
            grid.recognising(move |holder, index| *holder == ElementId::from(card_id(own[index])));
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
    assert!(!built.contains(&COLUMNS), "{built:?}");
}

fn scroll(
    by: f32,
    cx: &mut VisualTestContext,
) {
    cx.simulate_event(ScrollWheelEvent {
        position: point(px(500.0), px(300.0)),
        delta: ScrollDelta::Pixels(point(px(0.0), px(by))),
        ..ScrollWheelEvent::default()
    });
    cx.run_until_parked();
}

#[gpui::test]
fn a_card_that_is_scrolled_out_of_view_keeps_the_keyboard(cx: &mut TestAppContext) {
    let changes: [fn(&mut Vec<usize>); 4] = [
        |_| {},
        |cards| cards.insert(0, COUNT),
        |cards| cards.retain(|card| *card != 0),
        |cards| cards.reverse(),
    ];
    for (which, change) in changes.into_iter().enumerate() {
        for card in [1, UNLOADED] {
            let (host, cx) = open(cx, |_, _| Host::default());
            cx.update(|window, _| window.activate_window());
            focus_first(cx);
            (0..card).for_each(|_| cx.update(|window, _| window.focus_next()));
            cx.run_until_parked();
            let had_it = cx.update(|window, cx| window.focused(cx));
            assert!(had_it.is_some());
            scroll(-6000.0, cx);
            let built = host.read_with(cx, |host, _| host.built.borrow().clone());
            assert!(!built.contains(&(2 * COLUMNS)), "{built:?}");
            host.update(cx, |host, cx| {
                let mut cards = host.cards.to_vec();
                change(&mut cards);
                host.cards = Rc::new(cards);
                cx.notify();
            });
            cx.run_until_parked();
            scroll(6000.0, cx);
            let has_it = cx.update(|window, cx| window.focused(cx));
            assert_eq!(has_it, had_it, "{which} {card}");
        }
    }
}

#[gpui::test]
fn a_card_out_of_view_keeps_its_place_in_the_order_of_tab(cx: &mut TestAppContext) {
    const AWAY: f32 = 9000.0;
    let steps: [fn(&mut Window); 2] = [Window::focus_next, Window::focus_prev];
    for (card, by) in [(6, -AWAY), (200, AWAY)] {
        for (step, back) in [(steps[0], steps[1]), (steps[1], steps[0])] {
            let (host, cx) = open(cx, |_, _| Host::default());
            cx.update(|window, _| window.activate_window());
            focus_first(cx);
            for _ in 0..card {
                cx.update(|window, _| window.focus_next());
                cx.run_until_parked();
            }
            cx.update(|window, _| step(window));
            cx.run_until_parked();
            let beside = cx.update(|window, cx| window.focused(cx));
            cx.update(|window, _| back(window));
            cx.run_until_parked();
            scroll(by, cx);
            let built = host.read_with(cx, |host, _| host.built.borrow().clone());
            let row = card / COLUMNS * COLUMNS;
            assert!(!built.contains(&(row + 2 * COLUMNS)), "{built:?}");
            cx.update(|window, _| step(window));
            let reached = cx.update(|window, cx| window.focused(cx));
            assert_eq!(reached, beside, "{card}");
        }
    }
}

fn reached(
    counts: [usize; 2],
    cx: &mut VisualTestContext,
) -> Option<(usize, usize)> {
    cx.run_until_parked();
    let mut cards = (0..2).flat_map(|grid| (0..counts[grid]).map(move |card| (grid, card)));
    cx.update(|_, cx| cards.find(|(grid, card)| is_the_holder(&id_in(*grid, *card).into(), cx)))
}

fn go(
    step: fn(&mut Window),
    times: usize,
    cx: &mut VisualTestContext,
) {
    for _ in 0..times {
        cx.update(|window, _| step(window));
        cx.run_until_parked();
    }
}

#[gpui::test]
fn tab_goes_into_a_grid_and_across_to_the_next_one_from_far_away(cx: &mut TestAppContext) {
    const MANY: usize = 60;
    const AWAY: f32 = 9000.0;
    let (next, previous): (fn(&mut Window), fn(&mut Window)) =
        (Window::focus_next, Window::focus_prev);
    let counts = [MANY, MANY];
    let (_, cx) = open(cx, move |_, _| TwoGrids(counts));
    cx.update(|window, _| window.activate_window());
    focus_first(cx);
    scroll(-AWAY, cx);
    go(next, 1, cx);
    assert_eq!(reached(counts, cx), Some((0, 0)), "in from above");
    go(previous, 2, cx);
    scroll(AWAY, cx);
    go(previous, 1, cx);
    assert_eq!(reached(counts, cx), Some((1, MANY - 1)), "in from below");
    go(previous, MANY - 1, cx);
    assert_eq!(reached(counts, cx), Some((1, 0)));
    for by in [AWAY, -AWAY] {
        scroll(by, cx);
        go(previous, 1, cx);
        assert_eq!(reached(counts, cx), Some((0, MANY - 1)), "up, {by}");
        scroll(by, cx);
        go(next, 1, cx);
        assert_eq!(reached(counts, cx), Some((1, 0)), "down, {by}");
    }
}

#[gpui::test]
fn an_empty_grid_is_passed_over_and_a_single_card_is_reached_once(cx: &mut TestAppContext) {
    for (counts, wanted) in [
        ([0, 0], vec![]),
        ([0, 1], vec![(1, 0)]),
        ([1, 0], vec![(0, 0)]),
        ([1, 2], vec![(0, 0), (1, 0), (1, 1)]),
    ] {
        let (_, cx) = open(cx, move |_, _| TwoGrids(counts));
        cx.update(|window, _| window.activate_window());
        focus_first(cx);
        for card in wanted {
            go(Window::focus_next, 1, cx);
            assert_eq!(reached(counts, cx), Some(card), "{counts:?}");
        }
        go(Window::focus_next, 1, cx);
        assert_eq!(reached(counts, cx), None, "after both, {counts:?}");
    }
}
