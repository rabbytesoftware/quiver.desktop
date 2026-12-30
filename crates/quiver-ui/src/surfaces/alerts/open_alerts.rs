use std::collections::HashMap;

use gpui::{App, Context, Global, Subscription, Window, WindowId};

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

pub fn observe_alerts<Observer: 'static>(
    window: &Window,
    cx: &mut Context<Observer>,
    changed: impl FnMut(&mut Observer, &mut Window, &mut Context<Observer>) + 'static,
) -> Subscription {
    cx.observe_global_in::<OpenAlerts>(window, changed)
}

pub(super) fn on_changed_alerts(
    cx: &mut App,
    changed: impl FnMut(&mut App) + 'static,
) -> Subscription {
    cx.observe_global::<OpenAlerts>(changed)
}

pub(crate) fn keep_alert(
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

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{Empty, TestAppContext};

    use super::*;

    #[gpui::test]
    fn each_window_has_its_own_alert_until_it_ends(cx: &mut TestAppContext) {
        let [one, other] = [(); 2].map(|()| cx.add_window(|_, _| Empty).window_id());
        let heard = Rc::<RefCell<Vec<_>>>::default();
        let alert = |name: &'static str| {
            let (forward, end) = (heard.clone(), heard.clone());
            OpenAlert::ended_by(move || end.borrow_mut().push(format!("{name} ended")))
                .brought_forward_by(move || forward.borrow_mut().push(format!("{name} came")))
        };
        cx.update(|cx| {
            assert_eq!([one, other].map(|id| has_an_alert(id, cx)), [false, false]);
            keep_alert(one, alert("one"), cx);
            assert_eq!([one, other].map(|id| has_an_alert(id, cx)), [true, false]);
            keep_alert(other, alert("other"), cx);
            bring_alert_forward(one, cx);
            end_alert(one, cx);
            end_alert(one, cx);
            bring_alert_forward(one, cx);
            assert_eq!([one, other].map(|id| has_an_alert(id, cx)), [false, true]);
        });
        assert_eq!(heard.take(), ["one came", "one ended"]);
    }
}
