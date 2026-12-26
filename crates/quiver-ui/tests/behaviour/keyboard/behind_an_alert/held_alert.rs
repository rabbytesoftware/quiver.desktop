use std::cell::RefCell;
use std::rc::Rc;

use gpui::{App, VisualTestContext, Window};
use quiver_ui::{
    AlertAnswer, AlertNotice, AlertRequest, AnswerFn, OpenAlert, SightFn, SystemAlert,
};

#[derive(Clone, Default)]
pub struct HeldAlert(Rc<RefCell<Vec<AnswerFn>>>);

impl HeldAlert {
    pub fn count(&self) -> usize {
        self.0.borrow().len()
    }

    pub fn answer(
        &self,
        answer: AlertAnswer,
        cx: &mut VisualTestContext,
    ) {
        let on_answer = self.0.borrow_mut().pop().unwrap();
        cx.update(|window, cx| on_answer(answer, window, cx));
        cx.run_until_parked();
    }
}

impl SystemAlert for HeldAlert {
    fn ask(
        &self,
        _: AlertRequest,
        on_answer: AnswerFn,
        _: &mut Window,
        _: &mut App,
    ) -> OpenAlert {
        self.0.borrow_mut().push(on_answer);
        OpenAlert::default()
    }

    fn tell(
        &self,
        _: AlertNotice,
        _: SightFn,
        _: &mut Window,
        _: &mut App,
    ) -> OpenAlert {
        OpenAlert::default()
    }
}
