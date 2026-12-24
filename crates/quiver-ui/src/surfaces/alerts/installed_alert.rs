use std::rc::Rc;

use gpui::{App, Global, Window};

use crate::surfaces::alerts::alert_answer::AlertAnswer;
use crate::surfaces::alerts::alert_notice::AlertNotice;
use crate::surfaces::alerts::alert_request::AlertRequest;
use crate::surfaces::alerts::alert_sight::AlertSight;
use crate::surfaces::alerts::open_notice::OpenNotice;
use crate::surfaces::alerts::system_alert::SystemAlert;

struct InstalledAlert(Rc<dyn SystemAlert>);

impl Global for InstalledAlert {}

pub fn install_alert(
    cx: &mut App,
    alert: impl SystemAlert + 'static,
) {
    cx.set_global(InstalledAlert(Rc::new(alert)));
}

pub fn ask_first(
    request: AlertRequest,
    go: impl FnOnce(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(alert) = cx.try_global::<InstalledAlert>() else {
        return log::warn!("no system alert is installed, so nothing was done");
    };
    let alert = alert.0.clone();
    let on_answer = |answer, window: &mut Window, cx: &mut App| {
        if answer == AlertAnswer::Go {
            go(window, cx);
        }
    };
    alert.ask(request, Box::new(on_answer), window, cx);
}

pub fn tell_in_alert(
    notice: AlertNotice,
    on_sight: impl FnOnce(AlertSight, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> OpenNotice {
    let on_sight = |sight, window: &mut Window, cx: &mut App| {
        window.defer(cx, move |window, cx| on_sight(sight, window, cx));
    };
    let Some(alert) = cx.try_global::<InstalledAlert>() else {
        on_sight(AlertSight::NotShown, window, cx);
        return OpenNotice::default();
    };
    let alert = alert.0.clone();
    alert.tell(notice, Box::new(on_sight), window, cx)
}
