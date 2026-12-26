use gpui::{Pixels, Point, Window};
use quiver_ui::MenuPlace;
#[cfg(not(target_os = "linux"))]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

#[derive(Clone, Copy)]
pub struct MenuAnchor {
    #[cfg(not(target_os = "linux"))]
    raw: Option<RawWindowHandle>,
    #[cfg(target_os = "linux")]
    on_screen: Option<Point<f32>>,
    #[cfg(not(target_os = "linux"))]
    in_window: Option<Point<Pixels>>,
}

unsafe impl Send for MenuAnchor {}

impl MenuAnchor {
    #[cfg(not(target_os = "linux"))]
    pub fn of(
        place: MenuPlace,
        window: &Window,
    ) -> Self {
        Self {
            raw: HasWindowHandle::window_handle(window)
                .ok()
                .map(|handle| handle.as_raw()),
            in_window: place.corner(),
        }
    }

    #[cfg(target_os = "linux")]
    pub fn of(
        place: MenuPlace,
        window: &Window,
    ) -> Self {
        let (origin, scale) = (window.bounds().origin, window.scale_factor());
        let on_screen = |corner: Point<Pixels>| (origin + corner).map(|at| f32::from(at) * scale);
        Self {
            on_screen: place.corner().map(on_screen),
        }
    }

    #[cfg(target_os = "linux")]
    pub(super) fn on_screen(self) -> Option<Point<f32>> {
        self.on_screen
    }

    #[cfg(not(target_os = "linux"))]
    pub(super) fn in_window(self) -> Option<Point<Pixels>> {
        self.in_window
    }

    #[cfg(not(target_os = "linux"))]
    pub(super) fn raw(self) -> Option<RawWindowHandle> {
        self.raw
    }
}
