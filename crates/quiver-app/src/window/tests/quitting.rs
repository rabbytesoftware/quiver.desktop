use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{Empty, TestAppContext};
use tokio::sync::mpsc::unbounded_channel;

use crate::window::quitting;

#[gpui::test]
fn closing_the_main_window_quits_though_an_arrow_s_window_is_open(cx: &mut TestAppContext) {
    let main = cx.add_window(|_, _| Empty).into();
    let arrow = cx.add_window(|_, _| Empty);
    let other = cx.add_window(|_, _| Empty);
    let quits = Rc::new(Cell::new(0));
    let counted = quits.clone();
    cx.update(|cx| {
        quitting::when_closed(main, cx, move |_| counted.set(counted.get() + 1));
    });

    arrow
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    assert_eq!(quits.get(), 0);

    main.update(cx, |_, window, _| window.remove_window())
        .unwrap();
    assert_eq!(quits.get(), 1);
    assert!(other.update(cx, |_, _, _| ()).is_ok());
}

#[gpui::test]
fn a_termination_signal_quits(cx: &mut TestAppContext) {
    let (tell, told) = unbounded_channel();
    let quits = Rc::new(Cell::new(0));
    let counted = quits.clone();
    cx.update(|cx| quitting::when_told(told, cx, move |_| counted.set(counted.get() + 1)));
    cx.run_until_parked();
    assert_eq!(quits.get(), 0);

    tell.send(()).unwrap();
    cx.run_until_parked();
    assert_eq!(quits.get(), 1);
}

#[gpui::test]
fn the_clean_up_has_ended_when_quitting_returns(cx: &mut TestAppContext) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let cleaned = seen.clone();
    cx.update(|cx| quitting::clean_up_first(cx, move |_| cleaned.borrow_mut().push("clean up")));

    cx.update(|cx| cx.shutdown());
    seen.borrow_mut().push("quit");

    assert_eq!(*seen.borrow(), ["clean up", "quit"]);
}
