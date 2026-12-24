#[cfg(target_os = "linux")]
mod gtk_alert;
#[cfg(any(windows, test))]
mod offered;
#[cfg(target_os = "macos")]
mod sheet;
#[cfg(windows)]
mod task_dialog;

use gpui::{App, Window};
use quiver_ui::{AlertAnswer, AlertNotice, AlertRequest, AnswerFn, SightFn, SystemAlert};

#[cfg(target_os = "linux")]
use gtk_alert::{ask, tell};
#[cfg(target_os = "macos")]
use sheet::{ask, tell};
#[cfg(windows)]
use task_dialog::{ask, tell};

pub struct NativeAlert;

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
        asking.detach();
    }

    fn tell(
        &self,
        notice: AlertNotice,
        on_sight: SightFn,
        window: &mut Window,
        cx: &mut App,
    ) {
        let telling = window.spawn(cx, async move |cx| {
            let sight = tell(&notice, cx).await;
            cx.update(|window, cx| on_sight(sight, window, cx)).ok();
        });
        telling.detach();
    }
}
