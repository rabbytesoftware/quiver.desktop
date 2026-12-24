use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use gpui::{App, VisualTestContext, Window};
use quiver_ui::{install_alert, AlertAnswer, AlertRequest, AnswerFn, SystemAlert};
use tokio::sync::Notify;

#[derive(Clone, Default)]
pub(crate) struct AlertInHand {
    asked: Rc<RefCell<VecDeque<(AlertRequest, AnswerFn)>>>,
    arrived: Rc<Notify>,
}

impl SystemAlert for AlertInHand {
    fn ask(
        &self,
        request: AlertRequest,
        on_answer: AnswerFn,
        _: &mut Window,
        _: &mut App,
    ) {
        self.asked.borrow_mut().push_back((request, on_answer));
        self.arrived.notify_one();
    }

    fn withdraw(&self) {
        self.asked.take();
    }
}

impl AlertInHand {
    pub(crate) fn install(cx: &mut App) -> Self {
        let alert = Self::default();
        install_alert(cx, alert.clone());
        alert
    }

    pub(crate) async fn asked(&self) {
        while self.asked.borrow().is_empty() {
            self.arrived.notified().await;
        }
    }

    pub(crate) fn question(&self) -> Option<AlertRequest> {
        let asked = self.asked.borrow();
        asked.front().map(|(request, _)| request.clone())
    }

    pub(crate) fn answer(
        &self,
        answer: AlertAnswer,
        cx: &mut VisualTestContext,
    ) {
        let (_, on_answer) = self.asked.borrow_mut().pop_front().unwrap();
        cx.update(|window, cx| on_answer(answer, window, cx));
        cx.run_until_parked();
    }
}

mod tests {
    use std::cell::Cell;

    use gpui::{Empty, TestAppContext};
    use quiver_ui::{ask_first, AlertRole};

    use super::*;

    #[gpui::test]
    fn a_question_waits_for_its_answer(cx: &mut TestAppContext) {
        let alert = cx.update(AlertInHand::install);
        let (_, cx) = cx.add_window_view(|_, _| Empty);
        let question = AlertRequest {
            title: "Remove Lab?".into(),
            message: "It is gone.".into(),
            cancel: "Cancel".into(),
            go: "Remove".into(),
            role: AlertRole::Destructive,
        };
        for (answer, goes) in [(AlertAnswer::Cancel, false), (AlertAnswer::Go, true)] {
            let went = Rc::new(Cell::new(false));
            let (told, request) = (went.clone(), question.clone());
            cx.update(|window, cx| {
                ask_first(request, move |_, _| told.set(true), window, cx);
            });
            assert_eq!(alert.question().as_ref(), Some(&question));
            alert.answer(answer, cx);
            assert_eq!((went.get(), alert.question()), (goes, None));
        }
    }
}
