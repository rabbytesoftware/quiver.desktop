use std::rc::Weak;

use gpui::App;

use crate::surfaces::alerts::installed_alert::installed_alert;

#[derive(Clone)]
pub struct OpenQuestion(pub(super) Weak<()>);

impl OpenQuestion {
    pub fn withdraw(
        &self,
        cx: &App,
    ) {
        let is_open = self.0.strong_count() > 0;
        if let Some(alert) = installed_alert(cx).filter(|_| is_open) {
            alert.withdraw();
        }
    }
}
