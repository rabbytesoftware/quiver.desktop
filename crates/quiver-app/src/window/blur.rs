use gpui::Window;
use quiver_platform::Tone;
use quiver_theme::gradient::Backing;

#[cfg(target_os = "macos")]
pub(super) fn blur_behind(
    window: &Window,
    backing: Backing,
    tone: Tone,
) {
    if !backing.is_see_through() {
        return;
    }
    if let Err(error) = quiver_platform::macos::frost_window(window, tone) {
        log::warn!("the window stays without its blur: {error}");
    }
}

#[cfg(not(target_os = "macos"))]
pub(super) fn blur_behind(
    _: &Window,
    _: Backing,
    _: Tone,
) {
}
