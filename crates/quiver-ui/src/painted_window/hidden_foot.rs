use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Default)]
pub struct HiddenFoot(Rc<Cell<bool>>);

impl HiddenFoot {
    pub fn is_hidden(&self) -> bool {
        self.0.get()
    }

    pub(crate) fn hide(&self) {
        self.0.set(true);
    }

    pub(crate) fn show(&self) {
        self.0.set(false);
    }
}
