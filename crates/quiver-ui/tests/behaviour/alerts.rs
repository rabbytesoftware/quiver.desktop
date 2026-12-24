use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{App, Empty, TestAppContext, Window};
use quiver_ui::{ask_first, install_alert, tell_in_alert};
use quiver_ui::{
    AlertAnswer, AlertNotice, AlertRequest, AlertRole, AlertSight, AnswerFn, OpenAlert, SightFn,
    SystemAlert,
};

struct Answers {
    with: AlertAnswer,
    heard: Rc<RefCell<Vec<AlertRequest>>>,
    told: Rc<RefCell<Vec<AlertNotice>>>,
}

impl SystemAlert for Answers {
    fn ask(
        &self,
        request: AlertRequest,
        on_answer: AnswerFn,
        window: &mut Window,
        cx: &mut App,
    ) -> OpenAlert {
        self.heard.borrow_mut().push(request);
        on_answer(self.with, window, cx);
        OpenAlert::default()
    }

    fn tell(
        &self,
        notice: AlertNotice,
        on_sight: SightFn,
        window: &mut Window,
        cx: &mut App,
    ) -> OpenAlert {
        self.told.borrow_mut().push(notice);
        on_sight(AlertSight::Seen, window, cx);
        OpenAlert::default()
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

#[gpui::test]
fn without_an_alert_nothing_goes_ahead(cx: &mut TestAppContext) {
    assert!(!went(cx));
}

fn notice() -> AlertNotice {
    AlertNotice {
        line: "Couldn't save a.txt".into(),
        agree: "OK".into(),
    }
}

fn sight(cx: &mut TestAppContext) -> Option<AlertSight> {
    let sight = Rc::new(Cell::new(None));
    let (had, early) = (sight.clone(), sight.clone());
    let (_, window) = cx.add_window_view(|_, _| Empty);
    window.update(|window, cx| {
        drop(tell_in_alert(
            notice(),
            move |it, _, _| had.set(Some(it)),
            window,
            cx,
        ));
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
