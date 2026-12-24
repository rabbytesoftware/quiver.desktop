use std::rc::{Rc, Weak};

use gpui::{App, Global, Window};

use crate::surfaces::alerts::alert_answer::AlertAnswer;
use crate::surfaces::alerts::alert_request::AlertRequest;
use crate::surfaces::alerts::system_alert::SystemAlert;

struct InstalledAlert {
    alert: Rc<dyn SystemAlert>,
    question: Weak<()>,
}

impl Global for InstalledAlert {}

pub fn install_alert(
    cx: &mut App,
    alert: impl SystemAlert + 'static,
) {
    cx.set_global(InstalledAlert {
        alert: Rc::new(alert),
        question: Weak::new(),
    });
}

pub fn ask_first(
    request: AlertRequest,
    go: impl FnOnce(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    if !cx.has_global::<InstalledAlert>() {
        return log::warn!("no system alert is installed, so nothing was done");
    }
    let installed = cx.global_mut::<InstalledAlert>();
    let is_asking = installed.question.strong_count() > 0;
    if is_asking {
        return;
    }
    let question = Rc::new(());
    installed.question = Rc::downgrade(&question);
    let alert = installed.alert.clone();
    let on_answer = |answer, window: &mut Window, cx: &mut App| {
        drop(question);
        if answer == AlertAnswer::Go {
            go(window, cx);
        }
    };
    alert.ask(request, Box::new(on_answer), window, cx);
}
