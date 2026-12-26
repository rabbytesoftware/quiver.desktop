use std::cell::Cell;
use std::rc::Rc;

use objc2::rc::Retained;
use objc2_app_kit::{NSModalResponseCancel, NSWindow};

#[derive(Debug)]
pub struct OpenSheet {
    pub(super) parent: Retained<NSWindow>,
    pub(super) sheet: Retained<NSWindow>,
    pub(super) is_open: Rc<Cell<bool>>,
}

impl Drop for OpenSheet {
    fn drop(&mut self) {
        if !self.is_open.replace(false) {
            return;
        }
        self.parent
            .endSheet_returnCode(&self.sheet, NSModalResponseCancel);
        self.sheet.orderOut(None);
    }
}
