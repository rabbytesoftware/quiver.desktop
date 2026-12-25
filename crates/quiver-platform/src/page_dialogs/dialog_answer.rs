use std::cell::RefCell;

type Answer<T> = Box<dyn FnOnce(T)>;

pub struct DialogAnswer<T: Default>(RefCell<Option<Answer<T>>>);

impl<T: Default> DialogAnswer<T> {
    pub fn to(answer: impl FnOnce(T) + 'static) -> Self {
        Self(RefCell::new(Some(Box::new(answer))))
    }

    pub fn give(
        &self,
        given: T,
    ) -> bool {
        let answer = self.0.borrow_mut().take();
        let is_first = answer.is_some();
        if let Some(answer) = answer {
            answer(given);
        }
        is_first
    }
}

impl<T: Default> Drop for DialogAnswer<T> {
    fn drop(&mut self) {
        self.give(T::default());
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;

    fn answer() -> (DialogAnswer<bool>, Rc<RefCell<Vec<bool>>>) {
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
