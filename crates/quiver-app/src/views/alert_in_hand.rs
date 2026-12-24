use std::cell::RefCell;
use std::rc::Rc;

use gpui::{App, VisualTestContext, Window};
use quiver_ui::{
    install_alert, AlertAnswer, AlertNotice, AlertRequest, AlertSight, AnswerFn, OpenAlert,
    SightFn, SystemAlert,
};
use tokio::sync::Notify;

#[derive(Clone, Default)]
pub(crate) struct AlertInHand {
    asked: Rc<RefCell<Option<(AlertRequest, AnswerFn)>>>,
    arrived: Rc<Notify>,
    told: Rc<RefCell<Option<(AlertNotice, SightFn)>>>,
}

impl SystemAlert for AlertInHand {
    fn ask(
        &self,
        request: AlertRequest,
        on_answer: AnswerFn,
        _: &mut Window,
        _: &mut App,
    ) -> OpenAlert {
        let open = self.asked.replace(Some((request, on_answer)));
        assert!(open.is_none(), "two questions at once");
        self.arrived.notify_one();
        let asked = self.asked.clone();
        OpenAlert::ended_by(move || drop(asked.take()))
    }

    fn tell(
        &self,
        notice: AlertNotice,
        on_sight: SightFn,
        _: &mut Window,
        _: &mut App,
    ) -> OpenAlert {
        let open = self.told.replace(Some((notice, on_sight)));
        assert!(open.is_none(), "two notices at once");
        let told = self.told.clone();
        OpenAlert::ended_by(move || drop(told.take()))
    }
}

impl AlertInHand {
    pub(crate) fn install(cx: &mut App) -> Self {
        let alert = Self::default();
        install_alert(cx, alert.clone());
        alert
    }

    pub(crate) async fn asked(&self) {
        while self.asked.borrow().is_none() {
            self.arrived.notified().await;
        }
    }

    pub(crate) fn question(&self) -> Option<AlertRequest> {
        let asked = self.asked.borrow();
        asked.as_ref().map(|(request, _)| request.clone())
    }

    pub(crate) fn notice(&self) -> Option<AlertNotice> {
        let told = self.told.borrow();
        told.as_ref().map(|(notice, _)| notice.clone())
    }

    pub(crate) fn take_sight(&self) -> SightFn {
        let (_, on_sight) = self.told.take().unwrap();
        on_sight
    }

    pub(crate) fn sight(
        &self,
        sight: AlertSight,
        cx: &mut VisualTestContext,
    ) {
        let on_sight = self.take_sight();
        cx.update(|window, cx| on_sight(sight, window, cx));
        cx.run_until_parked();
    }

    pub(crate) fn answer(
        &self,
        answer: AlertAnswer,
        cx: &mut VisualTestContext,
    ) {
        let (_, on_answer) = self.asked.take().unwrap();
        cx.update(|window, cx| on_answer(answer, window, cx));
        cx.run_until_parked();
    }
}

mod tests {
    use std::cell::Cell;

    use gpui::{Empty, TestAppContext};
    use quiver_ui::{ask_first, AlertRole};

    use super::*;
    use crate::window::{close_window, ClosedBy};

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

    #[gpui::test]
    fn a_window_asks_one_question_at_a_time_and_it_ends_with_the_window(cx: &mut TestAppContext) {
        let alert = cx.update(AlertInHand::install);
        let (_, cx) = cx.add_window_view(|_, _| Empty);
        let went = Rc::new(Cell::new(false));
        let ask = |title: &str, window: &mut Window, cx: &mut App| {
            let told = went.clone();
            let question = AlertRequest {
                title: title.to_owned().into(),
                message: "It is gone.".into(),
                cancel: "Cancel".into(),
                go: "Remove".into(),
                role: AlertRole::Destructive,
            };
            ask_first(question, move |_, _| told.set(true), window, cx);
        };
        cx.update(|window, cx| {
            ask("Remove Lab?", window, cx);
            ask("Remove Doom?", window, cx);
        });
        let title = alert.question().map(|question| question.title);
        assert_eq!(title, Some("Remove Lab?".into()));

        cx.update(|window, cx| close_window(window, ClosedBy::Person, cx));
        cx.run_until_parked();
        assert_eq!((went.get(), alert.question()), (false, None));
    }
}
