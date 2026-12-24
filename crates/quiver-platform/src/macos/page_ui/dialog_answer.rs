use std::cell::RefCell;

type Answer = Box<dyn FnOnce(bool)>;

pub(super) struct DialogAnswer(RefCell<Option<Answer>>);

impl DialogAnswer {
    pub fn to(answer: impl FnOnce(bool) + 'static) -> Self {
        Self(RefCell::new(Some(Box::new(answer))))
    }

    pub fn give(
        &self,
        agreed: bool,
    ) -> bool {
        let answer = self.0.borrow_mut().take();
        let is_first = answer.is_some();
        if let Some(answer) = answer {
            answer(agreed);
        }
        is_first
    }
}

impl Drop for DialogAnswer {
    fn drop(&mut self) {
        self.give(false);
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;

    fn answer() -> (DialogAnswer, Rc<RefCell<Vec<bool>>>) {
        let given = Rc::new(RefCell::new(Vec::new()));
        let heard = given.clone();
        let answer = DialogAnswer::to(move |agreed| heard.borrow_mut().push(agreed));
        (answer, given)
    }

    #[test]
    fn a_dialog_is_answered_once() {
        let (answer, given) = answer();
        assert!(answer.give(true));
        assert!(!answer.give(false));
        drop(answer);
        assert_eq!(*given.borrow(), [true]);
    }

    #[test]
    fn a_dialog_that_goes_with_its_window_is_answered_no() {
        let (answer, given) = answer();
        drop(answer);
        assert_eq!(*given.borrow(), [false]);
    }
}
