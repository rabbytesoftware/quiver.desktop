#[cfg(target_os = "linux")]
mod alert_parents;
#[cfg(target_os = "linux")]
mod gtk_alert;
#[cfg(any(windows, test))]
mod offered;
#[cfg(target_os = "macos")]
mod sheet;
#[cfg(windows)]
mod task_dialog;

use gpui::{App, Window};
use quiver_ui::{
    AlertAnswer, AlertNotice, AlertRequest, AnswerFn, OpenAlert, SightFn, SystemAlert,
};

#[cfg(target_os = "linux")]
pub(crate) use alert_parents::AlertParents;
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
    ) -> OpenAlert {
        let answered = |answer: Option<AlertAnswer>, window: &mut Window, cx: &mut App| {
            let answer = answer.unwrap_or_else(|| {
                log::warn!("the system alert could not be shown");
                AlertAnswer::Cancel
            });
            on_answer(answer, window, cx);
        };
        ask(request, answered, window, cx)
    }

    fn tell(
        &self,
        notice: AlertNotice,
        on_sight: SightFn,
        window: &mut Window,
        cx: &mut App,
    ) -> OpenAlert {
        tell(notice, on_sight, window, cx)
    }
}
