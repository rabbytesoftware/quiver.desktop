#[cfg(target_os = "linux")]
mod answer_on_release;
#[cfg(target_os = "linux")]
mod gtk_alert;
#[cfg(target_os = "linux")]
mod gtk_shield;
#[cfg(any(windows, target_os = "macos", test))]
mod notice;
#[cfg(any(windows, target_os = "macos", test))]
mod question;
#[cfg(target_os = "macos")]
mod sheet;
#[cfg(target_os = "linux")]
mod shown_words;
#[cfg(windows)]
mod task_dialog;

use gpui::{App, Window};
use quiver_ui::{
    AlertAnswer, AlertNotice, AlertRequest, AnswerFn, OpenAlert, SightFn, SystemAlert,
};

#[cfg(target_os = "linux")]
pub(super) use gtk_alert::{add_button, dialog_saying, show_over};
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
                AlertAnswer::NotShown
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
