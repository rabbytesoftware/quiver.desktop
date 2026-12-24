use std::cell::RefCell;
use std::rc::Rc;

use gpui::{App, Entity};

use super::{close, AskedQuestion};
use crate::model::AppModel;

#[derive(Clone, Default)]
pub struct AskedRemoval {
    question: Rc<RefCell<AskedQuestion>>,
}

impl AskedRemoval {
    pub fn is_open(&self) -> bool {
        match &*self.question.borrow() {
            AskedQuestion::Waiting => true,
            AskedQuestion::Alert(question) => question.is_open(),
            AskedQuestion::Dialog(dialog) => dialog.upgrade().is_some(),
            AskedQuestion::Over => false,
        }
    }

    pub(super) fn turn_to(
        &self,
        question: AskedQuestion,
    ) {
        self.question.replace(question);
    }

    pub fn withdraw(
        &self,
        app: &Entity<AppModel>,
        cx: &mut App,
    ) {
        match self.question.replace(AskedQuestion::Over) {
            AskedQuestion::Alert(question) => question.withdraw(cx),
            AskedQuestion::Dialog(dialog) if dialog.upgrade().is_some() => close(app, cx),
            AskedQuestion::Waiting | AskedQuestion::Dialog(_) | AskedQuestion::Over => {}
        }
    }
}
