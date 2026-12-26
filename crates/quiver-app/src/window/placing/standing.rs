use gpui::{App, Pixels, Point, Window};
#[cfg(target_os = "linux")]
use quiver_platform::linux::WindowPlace;

#[cfg(target_os = "linux")]
use crate::services::X11Windows;

pub(in super::super) struct Standing {
    #[cfg(target_os = "linux")]
    place: Option<WindowPlace>,
}

#[cfg(target_os = "linux")]
impl Standing {
    pub fn of(
        window: &Window,
        cx: &App,
    ) -> Self {
        let id = X11Windows::of(window.window_handle().window_id(), cx);
        let place = id.and_then(|window| {
            let place = WindowPlace::of(window);
            place
                .map_err(|error| log::warn!("could not follow a window: {error}"))
                .ok()
        });
        Self { place }
    }

    pub fn stand_at(
        &self,
        origin: Point<Pixels>,
        window: &Window,
    ) {
        let Some(place) = &self.place else {
            return;
        };
        let scale = window.scale_factor();
        let pixel = |length: Pixels| (f32::from(length) * scale).round() as i32;
        if let Err(error) = place.stand_at(pixel(origin.x), pixel(origin.y)) {
            log::warn!("could not ask for a window's place: {error}");
        }
    }

    pub fn origin(
        &self,
        window: &Window,
    ) -> Option<Point<Pixels>> {
        let on_screen = self.place.as_ref()?.on_screen();
        let (x, y) = on_screen
            .map_err(|error| log::warn!("could not read a window's place: {error}"))
            .ok()?;
        let length = |pixel: i32| gpui::px(pixel as f32 / window.scale_factor());
        Some(gpui::point(length(x), length(y)))
    }

    pub fn renew(&self) {
        let Some(place) = &self.place else {
            return;
        };
        if let Err(error) = place.renew_hints() {
            log::warn!("could not renew a window's hints: {error}");
        }
    }
}

#[cfg(not(target_os = "linux"))]
impl Standing {
    pub fn of(
        _: &Window,
        _: &App,
    ) -> Self {
        Self {}
    }

    pub fn stand_at(
        &self,
        _: Point<Pixels>,
        _: &Window,
    ) {
    }

    pub fn origin(
        &self,
        _: &Window,
    ) -> Option<Point<Pixels>> {
        None
    }

    pub fn renew(&self) {}
}

#[cfg(test)]
impl Standing {
    pub fn nowhere() -> Self {
        Self {
            #[cfg(target_os = "linux")]
            place: None,
        }
    }
}
