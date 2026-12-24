use std::rc::{Rc, Weak};

use gpui::{App, WindowId};

use crate::surfaces::alerts::open_alerts::end_alert;

#[derive(Clone)]
pub struct OpenQuestion {
    window: WindowId,
    about: Weak<()>,
}

impl OpenQuestion {
    pub(super) fn of(
        window: WindowId,
        about: &Rc<()>,
    ) -> Self {
        Self {
            window,
            about: Rc::downgrade(about),
        }
    }

    pub fn is_open(&self) -> bool {
        self.about.strong_count() > 0
    }

    pub fn withdraw(
        &self,
        cx: &mut App,
    ) {
        if self.is_open() {
            end_alert(self.window, cx);
        }
    }
}
