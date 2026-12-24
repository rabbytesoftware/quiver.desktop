use gpui::SharedString;

use crate::surfaces::alerts::alert_role::AlertRole;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlertRequest {
    pub title: SharedString,
    pub message: SharedString,
    pub cancel: SharedString,
    pub go: SharedString,
    pub role: AlertRole,
}
