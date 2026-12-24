use objc2::rc::Retained;
use objc2_app_kit::{NSAlertSecondButtonReturn, NSWindow};

#[must_use]
pub struct OpenSheet {
    pub(super) window: Retained<NSWindow>,
    pub(super) sheet: Retained<NSWindow>,
}

impl Drop for OpenSheet {
    fn drop(&mut self) {
        let is_open = self.window.attachedSheet().as_ref() == Some(&self.sheet);
        if is_open {
            self.window
                .endSheet_returnCode(&self.sheet, NSAlertSecondButtonReturn);
        }
    }
}
