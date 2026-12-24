use std::rc::{Rc, Weak};

use gpui::{App, Global, Window};

use crate::surfaces::alerts::alert_answer::AlertAnswer;
use crate::surfaces::alerts::alert_request::AlertRequest;
use crate::surfaces::alerts::open_question::OpenQuestion;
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

pub(super) fn installed_alert(cx: &App) -> Option<Rc<dyn SystemAlert>> {
    let installed = cx.try_global::<InstalledAlert>()?;
    Some(installed.alert.clone())
}

pub fn ask_first(
    request: AlertRequest,
    go: impl FnOnce(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Option<OpenQuestion> {
    if !cx.has_global::<InstalledAlert>() {
        log::warn!("no system alert is installed, so nothing was done");
        return None;
    }
    let installed = cx.global_mut::<InstalledAlert>();
    let is_asking = installed.question.strong_count() > 0;
    if is_asking {
        return None;
    }
    let question = Rc::new(());
    let open = OpenQuestion(Rc::downgrade(&question));
    installed.question = Rc::downgrade(&question);
    let alert = installed.alert.clone();
    let on_answer = |answer, window: &mut Window, cx: &mut App| {
        drop(question);
        if answer == AlertAnswer::Go {
            go(window, cx);
        }
    };
    alert.ask(request, Box::new(on_answer), window, cx);
    Some(open)
}
