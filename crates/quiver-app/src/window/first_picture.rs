use anyhow::Context as _;
use gpui::Window;
use quiver_platform::windows::Cloak;

use super::win32_window;

pub(super) fn show_with_its_first_picture(window: &Window) {
    match cloaked(window) {
        Ok(cloak) => take_off_once_drawn(cloak, window),
        Err(error) => log::warn!("the window is seen before its first picture: {error}"),
    }
}

fn cloaked(window: &Window) -> anyhow::Result<Cloak> {
    let handle = win32_window(window).context("it is no window of Windows")?;
    Ok(Cloak::over(handle)?)
}

fn take_off_once_drawn(
    cloak: Cloak,
    window: &Window,
) {
    window.on_next_frame(move |window, _| {
        window.on_next_frame(move |_, _| take_off(cloak));
    });
}

fn take_off(cloak: Cloak) {
    if let Err(error) = cloak.take_off() {
        log::error!("the window stays unseen: {error}");
    }
}
