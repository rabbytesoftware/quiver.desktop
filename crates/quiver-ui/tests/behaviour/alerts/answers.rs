use std::cell::RefCell;
use std::rc::Rc;

use gpui::{App, Window};
use quiver_ui::{
    AlertAnswer, AlertNotice, AlertRequest, AlertSight, AnswerFn, OpenAlert, SightFn, SystemAlert,
};

pub(super) struct Answers {
    pub(super) with: AlertAnswer,
    pub(super) heard: Rc<RefCell<Vec<AlertRequest>>>,
    pub(super) told: Rc<RefCell<Vec<AlertNotice>>>,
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
