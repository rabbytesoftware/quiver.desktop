use anyhow::Context as _;
use gpui::{App, Window};
use quiver_platform::windows::Cloak;

use super::Win32Windows;

pub(super) fn show_with_its_first_picture(
    window: &Window,
    cx: &App,
) {
    match cloaked(window, cx) {
        Ok(cloak) => take_off_once_drawn(cloak, window),
        Err(error) => log::warn!("the window is seen before its first picture: {error}"),
    }
}

fn cloaked(
    window: &Window,
    cx: &App,
) -> anyhow::Result<Cloak> {
    let handle = Win32Windows::of(window, cx).context("it is no window of Windows")?;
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
