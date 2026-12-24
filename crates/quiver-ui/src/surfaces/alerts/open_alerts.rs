use std::collections::HashMap;

use gpui::{App, Global, WindowId};

use crate::surfaces::alerts::open_alert::OpenAlert;

#[derive(Default)]
struct OpenAlerts(HashMap<WindowId, OpenAlert>);

impl Global for OpenAlerts {}

pub fn has_an_alert(
    window: WindowId,
    cx: &App,
) -> bool {
    alert_of(window, cx).is_some()
}

pub(super) fn keep_alert(
    window: WindowId,
    alert: OpenAlert,
    cx: &mut App,
) {
    cx.default_global::<OpenAlerts>().0.insert(window, alert);
}

pub(super) fn bring_alert_forward(
    window: WindowId,
    cx: &App,
) {
    if let Some(alert) = alert_of(window, cx) {
        alert.come_forward();
    }
}

pub fn end_alert(
    window: WindowId,
    cx: &mut App,
) {
    drop(cx.default_global::<OpenAlerts>().0.remove(&window));
}

fn alert_of(
    window: WindowId,
    cx: &App,
) -> Option<&OpenAlert> {
    cx.try_global::<OpenAlerts>()?.0.get(&window)
}
