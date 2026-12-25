use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{App, VisualTestContext, Window};
use quiver_ui::{
    AlertAnswer, AlertNotice, AlertRequest, AlertSight, AnswerFn, OpenAlert, SightFn, SystemAlert,
};

#[derive(Clone, Default)]
pub(super) struct Unanswered {
    asked: Rc<RefCell<Vec<AnswerFn>>>,
    pub(super) ended: Rc<Cell<usize>>,
}

impl SystemAlert for Unanswered {
    fn ask(
        &self,
        _: AlertRequest,
        on_answer: AnswerFn,
        _: &mut Window,
        _: &mut App,
    ) -> OpenAlert {
        self.asked.borrow_mut().push(on_answer);
        let ended = self.ended.clone();
        OpenAlert::ended_by(move || ended.set(ended.get() + 1))
    }

    fn tell(
        &self,
        _: AlertNotice,
        on_sight: SightFn,
        window: &mut Window,
        cx: &mut App,
    ) -> OpenAlert {
        on_sight(AlertSight::NotShown, window, cx);
        OpenAlert::default()
    }
}

impl Unanswered {
    pub(super) fn answer_the_oldest(
        &self,
        window: &mut VisualTestContext,
    ) {
        let on_answer = self.asked.borrow_mut().remove(0);
        window.update(|window, cx| on_answer(AlertAnswer::Go, window, cx));
        window.run_until_parked();
    }
}
