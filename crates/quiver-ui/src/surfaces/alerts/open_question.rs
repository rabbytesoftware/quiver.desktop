use std::rc::Weak;

use gpui::App;

use crate::surfaces::alerts::installed_alert::installed_alert;

#[derive(Clone)]
pub struct OpenQuestion(pub(super) Weak<()>);

impl OpenQuestion {
    pub fn is_open(&self) -> bool {
        self.0.strong_count() > 0
    }

    pub fn withdraw(
        &self,
        cx: &App,
    ) {
        if let Some(alert) = installed_alert(cx).filter(|_| self.is_open()) {
            alert.withdraw();
        }
    }
}
