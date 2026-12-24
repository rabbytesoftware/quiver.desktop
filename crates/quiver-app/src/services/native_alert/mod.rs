#[cfg(target_os = "linux")]
mod gtk_alert;
#[cfg(any(windows, target_os = "macos", test))]
mod question;
#[cfg(target_os = "macos")]
mod sheet;
#[cfg(windows)]
mod task_dialog;

use std::cell::RefCell;

use gpui::{App, Task, Window};
use quiver_ui::{AlertAnswer, AlertRequest, AnswerFn, SystemAlert};

#[cfg(target_os = "linux")]
use gtk_alert::ask;
#[cfg(target_os = "macos")]
use sheet::ask;
#[cfg(windows)]
use task_dialog::ask;

#[derive(Default)]
pub struct NativeAlert {
    asking: RefCell<Option<Task<()>>>,
}

impl SystemAlert for NativeAlert {
    fn ask(
        &self,
        request: AlertRequest,
        on_answer: AnswerFn,
        window: &mut Window,
        cx: &mut App,
    ) {
        let asking = window.spawn(cx, async move |cx| {
            let answer = ask(&request, cx).await.unwrap_or_else(|| {
                log::warn!("the system alert could not be shown");
                AlertAnswer::Cancel
            });
            cx.update(|window, cx| on_answer(answer, window, cx)).ok();
        });
        self.asking.replace(Some(asking));
    }

    fn withdraw(&self) {
        self.asking.take();
    }
}
