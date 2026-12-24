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
    window.update(|window, cx| ask_first(question(), move |_, _| told.set(true), window, cx));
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

#[gpui::test]
fn without_an_alert_nothing_goes_ahead(cx: &mut TestAppContext) {
    assert!(!went(cx));
}
