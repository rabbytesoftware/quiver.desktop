use gpui::{px, size, App, Bounds, DisplayId, WindowBounds};
use quiver_platform::placement::{Place, SavedWindow, Screen, Sizes};

use super::screens::{bounds_of, displays, name_of, screen_of};

pub(in super::super) struct Opening {
    pub bounds: WindowBounds,
    pub display: Option<DisplayId>,
}

impl Opening {
    pub fn of(
        saved: Option<&SavedWindow>,
        sizes: Sizes,
        cx: &App,
    ) -> Self {
        let displays = displays(cx);
        let screens: Vec<Screen> = displays.iter().map(screen_of).collect();
        let Some(place) = Place::of(saved, &screens, sizes) else {
            let first = size(px(sizes.first.width as f32), px(sizes.first.height as f32));
            return Self {
                bounds: WindowBounds::Windowed(Bounds::centered(None, first, cx)),
                display: None,
            };
        };
        let bounds = bounds_of(place.frame);
        Self {
            bounds: match place.maximized {
                true => WindowBounds::Maximized(bounds),
                false => WindowBounds::Windowed(bounds),
            },
            display: displays
                .iter()
                .find(|display| Some(name_of(display)) == place.screen)
                .map(|display| display.id()),
        }
    }
}
