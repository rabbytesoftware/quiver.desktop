use std::cell::RefCell;
use std::rc::Rc;

use gpui::{App, Window};
use quiver_ui::{
    AlertAnswer, AlertRequest, AnswerFn, MenuLine, MenuPlace, PickFn, SystemAlert, SystemMenu,
};

#[derive(Clone, Default)]
pub struct Questions(pub Rc<RefCell<Vec<&'static str>>>);

impl SystemAlert for Questions {
    fn ask(
        &self,
        _: AlertRequest,
        on_answer: AnswerFn,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0.borrow_mut().push("question");
        on_answer(AlertAnswer::Cancel, window, cx);
    }

    fn withdraw(&self) {}
}

impl SystemMenu for Questions {
    fn open(
        &self,
        _: MenuPlace,
        _: Vec<MenuLine>,
        on_pick: PickFn,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0.borrow_mut().push("menu");
        on_pick(Some(0), window, cx);
    }
}
