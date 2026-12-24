use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{App, Empty, TestAppContext, Window};
use quiver_ui::{ask_first, install_alert};
use quiver_ui::{AlertAnswer, AlertRequest, AlertRole, AnswerFn, SystemAlert};

struct Answers {
    with: AlertAnswer,
    heard: Rc<RefCell<Vec<AlertRequest>>>,
}

impl SystemAlert for Answers {
    fn ask(
        &self,
        request: AlertRequest,
        on_answer: AnswerFn,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.heard.borrow_mut().push(request);
        on_answer(self.with, window, cx);
    }

    fn withdraw(&self) {}
}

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
    went.get()
}

#[gpui::test]
fn only_a_yes_goes_ahead(cx: &mut TestAppContext) {
    for (with, expected) in [(AlertAnswer::Go, true), (AlertAnswer::Cancel, false)] {
        let heard = Rc::default();
        let alert = Answers {
            with,
            heard: Rc::clone(&heard),
        };
        cx.update(|cx| install_alert(cx, alert));
        assert_eq!(went(cx), expected, "{with:?}");
        assert_eq!(*heard.borrow(), [question()]);
    }
}

#[derive(Clone, Default)]
struct Unanswered(Rc<RefCell<Vec<(AlertRequest, AnswerFn)>>>);

impl SystemAlert for Unanswered {
    fn ask(
        &self,
        request: AlertRequest,
        on_answer: AnswerFn,
        _: &mut Window,
        _: &mut App,
    ) {
        self.0.borrow_mut().push((request, on_answer));
    }

    fn withdraw(&self) {
        self.0.borrow_mut().clear();
    }
}

#[gpui::test]
fn while_a_question_is_open_no_other_is_asked(cx: &mut TestAppContext) {
    let alert = Unanswered::default();
    cx.update(|cx| install_alert(cx, alert.clone()));
    let went = Rc::new(Cell::new(0));
    let ask = |cx: &mut TestAppContext| {
        let told = went.clone();
        let (_, window) = cx.add_window_view(|_, _| Empty);
        let go = move |_: &mut Window, _: &mut App| told.set(told.get() + 1);
        window.update(|window, cx| {
            ask_first(question(), go, window, cx);
        });
    };
    ask(cx);
    ask(cx);
    assert_eq!(alert.0.borrow().len(), 1);
    let (_, on_answer) = alert.0.borrow_mut().remove(0);
    let (_, window) = cx.add_window_view(|_, _| Empty);
    window.update(|window, cx| on_answer(AlertAnswer::Go, window, cx));
    assert_eq!(went.get(), 1);
    for _ in 0..2 {
        ask(cx);
        assert_eq!(alert.0.borrow().len(), 1);
        let closed_with_its_window = alert.0.borrow_mut().remove(0);
        drop(closed_with_its_window);
    }
    assert_eq!(went.get(), 1);
}

#[gpui::test]
fn a_question_that_is_withdrawn_goes_and_an_older_one_takes_no_other_along(
    cx: &mut TestAppContext
) {
    let alert = Unanswered::default();
    cx.update(|cx| install_alert(cx, alert.clone()));
    let ask = |cx: &mut TestAppContext| {
        let (_, window) = cx.add_window_view(|_, _| Empty);
        window.update(|window, cx| ask_first(question(), |_, _| (), window, cx))
    };
    let first = ask(cx).unwrap();
    cx.update(|cx| first.withdraw(cx));
    assert_eq!(alert.0.borrow().len(), 0);
    ask(cx).unwrap();
    cx.update(|cx| first.withdraw(cx));
    assert_eq!(alert.0.borrow().len(), 1);
}

#[gpui::test]
fn without_an_alert_nothing_goes_ahead(cx: &mut TestAppContext) {
    assert!(!went(cx));
}
