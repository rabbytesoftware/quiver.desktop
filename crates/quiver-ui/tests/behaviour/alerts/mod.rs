mod answers;
mod unanswered;

use std::cell::Cell;
use std::rc::Rc;

use gpui::{App, Empty, TestAppContext, VisualTestContext, Window};
use quiver_ui::{
    ask_first, install_alert, tell_in_alert, AlertAnswer, AlertNotice, AlertRequest, AlertRole,
    AlertSight, OpenAlert, OpenQuestion,
};

use answers::Answers;
use unanswered::Unanswered;

fn question() -> AlertRequest {
    AlertRequest {
        title: "Remove Lab?".into(),
        message: "It is gone.".into(),
        cancel: "Cancel".into(),
        go: "Remove".into(),
        role: AlertRole::Destructive,
    }
}

fn went(cx: &mut TestAppContext) -> bool {
    let went = Rc::new(Cell::new(false));
    let told = went.clone();
    let (_, window) = cx.add_window_view(|_, _| Empty);
    window.update(|window, cx| {
        ask_first(question(), move |_, _| told.set(true), window, cx);
    });
    window.run_until_parked();
    went.get()
}

#[gpui::test]
fn only_a_yes_goes_ahead(cx: &mut TestAppContext) {
    for (with, expected) in [(AlertAnswer::Go, true), (AlertAnswer::Cancel, false)] {
        let heard = Rc::default();
        let alert = Answers {
            with,
            heard: Rc::clone(&heard),
            told: Rc::default(),
        };
        cx.update(|cx| install_alert(cx, alert));
        assert_eq!(went(cx), expected, "{with:?}");
        assert_eq!(*heard.borrow(), [question()]);
    }
}

fn ask(
    went: &Rc<Cell<usize>>,
    window: &mut VisualTestContext,
) -> Option<OpenQuestion> {
    let told = went.clone();
    let go = move |_: &mut Window, _: &mut App| told.set(told.get() + 1);
    window.update(|window, cx| ask_first(question(), go, window, cx))
}

#[gpui::test]
fn while_a_window_has_a_question_it_asks_no_other(cx: &mut TestAppContext) {
    let alert = Unanswered::default();
    cx.update(|cx| install_alert(cx, alert.clone()));
    let (_, window) = cx.add_window_view(|_, _| Empty);
    let went = Rc::default();
    let first = ask(&went, window).unwrap();
    assert!(ask(&went, window).is_none());
    assert!(first.is_open());
    alert.answer_the_oldest(window);
    assert!(!first.is_open());
    assert_eq!((went.get(), alert.ended.get()), (1, 1));
    assert!(ask(&went, window).is_some());
}

#[gpui::test]
fn a_withdrawn_question_ends_and_neither_goes_ahead_nor_takes_the_next_one_along(
    cx: &mut TestAppContext
) {
    let alert = Unanswered::default();
    cx.update(|cx| install_alert(cx, alert.clone()));
    let (_, window) = cx.add_window_view(|_, _| Empty);
    let went = Rc::default();
    let first = ask(&went, window).unwrap();
    window.update(|_, cx| first.withdraw(cx));
    assert_eq!((first.is_open(), alert.ended.get()), (false, 1));
    let next = ask(&went, window).unwrap();
    window.update(|_, cx| first.withdraw(cx));
    alert.answer_the_oldest(window);
    assert_eq!((went.get(), next.is_open()), (0, true));
    alert.answer_the_oldest(window);
    assert_eq!((went.get(), next.is_open()), (1, false));
}

#[gpui::test]
fn without_an_alert_nothing_goes_ahead(cx: &mut TestAppContext) {
    assert!(!went(cx));
}

fn notice() -> AlertNotice {
    AlertNotice {
        title: "Couldn't save a.txt".into(),
        message: None,
        agree: "OK".into(),
    }
}

fn sight(cx: &mut TestAppContext) -> Option<AlertSight> {
    let sight = Rc::new(Cell::new(None));
    let (had, early) = (sight.clone(), sight.clone());
    let (_, window) = cx.add_window_view(|_, _| Empty);
    window.update(|window, cx| {
        tell_in_alert(notice(), move |it, _, _| had.set(Some(it)), window, cx);
        assert_eq!(early.get(), None);
    });
    window.run_until_parked();
    sight.get()
}

#[gpui::test]
fn a_notice_says_whether_it_was_seen(cx: &mut TestAppContext) {
    assert_eq!(sight(cx), Some(AlertSight::NotShown));
    let told = Rc::default();
    let alert = Answers {
        with: AlertAnswer::Cancel,
        heard: Rc::default(),
        told: Rc::clone(&told),
    };
    cx.update(|cx| install_alert(cx, alert));
    assert_eq!(sight(cx), Some(AlertSight::Seen));
    assert_eq!(*told.borrow(), [notice()]);
}

#[test]
fn a_notice_that_is_let_go_ends_once() {
    let ends = Rc::new(Cell::new(0));
    let counted = ends.clone();
    let open = OpenAlert::ended_by(move || counted.set(counted.get() + 1));
    assert_eq!(ends.get(), 0);
    drop(open);
    assert_eq!(ends.get(), 1);
}
