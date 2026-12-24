use std::rc::Rc;

use gpui::{App, Global, Window};

use crate::surfaces::alerts::alert_answer::AlertAnswer;
use crate::surfaces::alerts::alert_guard::keep_shortcuts_from_behind_alerts;
use crate::surfaces::alerts::alert_notice::AlertNotice;
use crate::surfaces::alerts::alert_request::AlertRequest;
use crate::surfaces::alerts::alert_sight::AlertSight;
use crate::surfaces::alerts::open_alerts::{end_alert, has_an_alert, keep_alert};
use crate::surfaces::alerts::open_question::OpenQuestion;
use crate::surfaces::alerts::system_alert::SystemAlert;

struct InstalledAlert(Rc<dyn SystemAlert>);

impl Global for InstalledAlert {}

pub fn install_alert(
    cx: &mut App,
    alert: impl SystemAlert + 'static,
) {
    cx.set_global(InstalledAlert(Rc::new(alert)));
    keep_shortcuts_from_behind_alerts(cx);
}

pub fn ask_first(
    request: AlertRequest,
    go: impl FnOnce(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Option<OpenQuestion> {
    let Some(alert) = cx.try_global::<InstalledAlert>() else {
        log::warn!("no system alert is installed, so nothing was done");
        return None;
    };
    let (alert, asked_in) = (alert.0.clone(), window.window_handle().window_id());
    if has_an_alert(asked_in, cx) {
        log::debug!("a window has one alert at a time");
        return None;
    }
    let about = Rc::new(());
    let open = OpenQuestion::of(asked_in, &about);
    let asked = open.clone();
    let end = move |answer, window: &mut Window, cx: &mut App| {
        if !asked.is_open() {
            return;
        }
        end_alert(asked_in, cx);
        if answer == AlertAnswer::Go {
            go(window, cx);
        }
    };
    let on_answer = |answer, window: &mut Window, cx: &mut App| {
        window.defer(cx, move |window, cx| end(answer, window, cx));
    };
    let alert = alert.ask(request, Box::new(on_answer), window, cx);
    keep_alert(asked_in, alert.about(about), cx);
    Some(open)
}

pub fn tell_in_alert(
    notice: AlertNotice,
    on_sight: impl FnOnce(AlertSight, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let told_in = window.window_handle().window_id();
    let alert = cx.try_global::<InstalledAlert>();
    let free = alert.filter(|_| !has_an_alert(told_in, cx));
    let Some(alert) = free.map(|alert| alert.0.clone()) else {
        return window.defer(cx, |window, cx| on_sight(AlertSight::NotShown, window, cx));
    };
    let end = move |sight, window: &mut Window, cx: &mut App| {
        end_alert(told_in, cx);
        on_sight(sight, window, cx);
    };
    let on_sight = |sight, window: &mut Window, cx: &mut App| {
        window.defer(cx, move |window, cx| end(sight, window, cx));
    };
    let told = alert.tell(notice, Box::new(on_sight), window, cx);
    keep_alert(told_in, told, cx);
}
