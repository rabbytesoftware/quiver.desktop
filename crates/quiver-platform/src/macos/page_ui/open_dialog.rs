use std::rc::Rc;

use objc2::rc::Retained;
use objc2_app_kit::{NSModalResponseCancel, NSWindow};

use crate::page_dialogs::DialogAnswer;

pub(super) struct OpenDialog {
    pub sheet: Retained<NSWindow>,
    pub parent: Retained<NSWindow>,
    pub answer: Rc<DialogAnswer<bool>>,
}

impl Drop for OpenDialog {
    fn drop(&mut self) {
        let was_open = self.answer.give(false);
        if !was_open {
            return;
        }
        self.parent
            .endSheet_returnCode(&self.sheet, NSModalResponseCancel);
        self.sheet.orderOut(None);
    }
}
