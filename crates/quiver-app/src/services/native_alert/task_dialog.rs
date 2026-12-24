use gpui::{AsyncWindowContext, Window};
use quiver_platform::windows::ask_over;
use quiver_ui::{AlertAnswer, AlertRequest};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use super::question::question_of;

pub(super) async fn ask(
    request: &AlertRequest,
    cx: &mut AsyncWindowContext,
) -> Option<AlertAnswer> {
    let parent = cx.update(|window, _| win32_window(window)).ok()??;
    let question = question_of(request);
    let asking = cx
        .background_executor()
        .spawn(async move { ask_over(parent, &question) });
    match asking.await {
        Ok(true) => Some(AlertAnswer::Go),
        Ok(false) => Some(AlertAnswer::Cancel),
        Err(error) => {
            log::warn!("{error}");
            None
        }
    }
}

fn win32_window(window: &Window) -> Option<isize> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}
