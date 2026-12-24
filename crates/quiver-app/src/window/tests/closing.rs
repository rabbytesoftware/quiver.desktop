use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{px, size, TestAppContext, VisualTestContext};
use quiver_state::persistence::InMemoryKeyValueStore;

use super::open;
use crate::window::{close_window, memory, open_windows};

const KEY: &str = "window";

#[gpui::test]
fn the_shortcut_closes_a_window_the_way_its_button_does_and_only_once(cx: &mut TestAppContext) {
    let store = Arc::new(InMemoryKeyValueStore::default());
    let closed = Rc::new(Cell::new(0));
    let counted = closed.clone();
    let window = open(cx, (&store, KEY), move || counted.set(counted.get() + 1));

    window
        .update(cx, |_, window, cx| close_window(window, cx))
        .unwrap();

    assert_eq!(closed.get(), 1);
    assert!(cx.windows().is_empty());
    assert!(window.update(cx, |_, _, _| ()).is_err());
}

#[gpui::test]
fn the_button_runs_what_closing_runs(cx: &mut TestAppContext) {
    let store = Arc::new(InMemoryKeyValueStore::default());
    let closed = Rc::new(Cell::new(0));
    let counted = closed.clone();
    let window = open(cx, (&store, KEY), move || counted.set(counted.get() + 1));

    assert!(VisualTestContext::from_window(window, cx).simulate_close());

    assert_eq!(closed.get(), 1);
}

#[gpui::test]
fn a_window_remembers_the_size_it_had_when_it_closes_or_quiver_quits(cx: &mut TestAppContext) {
    let store = Arc::new(InMemoryKeyValueStore::default());
    let window = open(cx, (&store, KEY), || {});
    let visual = VisualTestContext::from_window(window, cx);

    visual.simulate_resize(size(px(1000.0), px(700.0)));
    cx.update(open_windows::remember_all);
    let first = memory::read(store.as_ref(), KEY).unwrap();
    assert_eq!((first.frame.width, first.frame.height), (1000.0, 700.0));

    visual.simulate_resize(size(px(900.0), px(650.0)));
    window
        .update(cx, |_, window, cx| close_window(window, cx))
        .unwrap();
    let last = memory::read(store.as_ref(), KEY).unwrap();
    assert_eq!((last.frame.width, last.frame.height), (900.0, 650.0));
}
