use std::cell::RefCell;
use std::rc::Rc;

use gpui::{App, VisualTestContext, Window};
use quiver_ui::{
    install_alert, AlertAnswer, AlertNotice, AlertRequest, AlertSight, AnswerFn, OpenNotice,
    SightFn, SystemAlert,
};

#[derive(Clone, Default)]
pub(crate) struct AlertInHand {
    asked: Rc<RefCell<Option<(AlertRequest, AnswerFn)>>>,
    told: Rc<RefCell<Option<(AlertNotice, SightFn)>>>,
}

impl SystemAlert for AlertInHand {
    fn ask(
        &self,
        request: AlertRequest,
        on_answer: AnswerFn,
        _: &mut Window,
        _: &mut App,
    ) {
        self.asked.replace(Some((request, on_answer)));
    }

    fn tell(
        &self,
        notice: AlertNotice,
        on_sight: SightFn,
        _: &mut Window,
        _: &mut App,
    ) -> OpenNotice {
        let open = self.told.replace(Some((notice, on_sight)));
        assert!(open.is_none(), "two notices at once");
        let told = self.told.clone();
        OpenNotice::ended_by(move || drop(told.take()))
    }
}

impl AlertInHand {
    pub(crate) fn install(cx: &mut App) -> Self {
        let alert = Self::default();
        install_alert(cx, alert.clone());
        alert
    }

    pub(crate) fn question(&self) -> Option<AlertRequest> {
        let asked = self.asked.borrow();
        asked.as_ref().map(|(request, _)| request.clone())
    }

    pub(crate) fn notice(&self) -> Option<AlertNotice> {
        let told = self.told.borrow();
        told.as_ref().map(|(notice, _)| notice.clone())
    }

    pub(crate) fn sight(
        &self,
        sight: AlertSight,
        cx: &mut VisualTestContext,
    ) {
        let (_, on_sight) = self.told.take().unwrap();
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
