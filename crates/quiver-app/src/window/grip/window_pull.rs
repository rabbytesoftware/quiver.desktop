use gpui::Window;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WindowPull {
    Move,
    Zoom,
}

impl WindowPull {
    pub(super) fn carry_out(
        self,
        window: &mut Window,
    ) {
        match self {
            Self::Move => move_window(window),
            Self::Zoom => window.titlebar_double_click(),
        }
    }
}

#[cfg(target_os = "macos")]
fn move_window(window: &Window) {
    if let Some(view) = quiver_platform::macos::HostView::of(window) {
        quiver_platform::macos::move_window(&view);
    }
}

#[cfg(not(target_os = "macos"))]
fn move_window(window: &Window) {
    window.start_window_move();
}
