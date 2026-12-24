use gpui::{point, px, size, App, Bounds, DisplayId, Pixels, Point, WindowBounds};
use quiver_platform::placement::{Place, SavedWindow, Screen, Sizes};

use super::super::closing::is_leaving;
use super::screens::{bounds_of, displays, name_of, screen_of};

const STEP: Pixels = px(24.0);

pub(in super::super) struct Opening {
    pub bounds: WindowBounds,
    pub display: Option<DisplayId>,
    pub returns_to: Option<Point<Pixels>>,
}

impl Opening {
    pub fn of(
        saved: Option<&SavedWindow>,
        sizes: Sizes,
        cx: &mut App,
    ) -> Self {
        let taken = corners(cx);
        let displays = displays(cx);
        let screens: Vec<Screen> = displays.iter().map(screen_of).collect();
        let Some(place) = Place::of(saved, &screens, sizes) else {
            let first = size(px(sizes.first.width as f32), px(sizes.first.height as f32));
            return Self {
                bounds: WindowBounds::Windowed(Bounds::centered(None, first, cx)),
                display: None,
                returns_to: None,
            };
        };
        let bounds = beside(bounds_of(place.frame), &taken);
        let is_kept = saved
            .is_some_and(|saved| (saved.frame.x, saved.frame.y) == (place.frame.x, place.frame.y));
        let returns_to = (is_kept && !place.maximized).then_some(bounds.origin);
        Self {
            bounds: match place.maximized {
                true => WindowBounds::Maximized(bounds),
                false => WindowBounds::Windowed(bounds),
            },
            display: displays
                .iter()
                .find(|display| Some(name_of(display)) == place.screen)
                .map(|display| display.id()),
            returns_to,
        }
    }
}

fn corners(cx: &mut App) -> Vec<Point<Pixels>> {
    let open = cx.windows().into_iter();
    let staying: Vec<_> = open
        .filter(|window| !is_leaving(window.window_id(), cx))
        .collect();
    staying
        .into_iter()
        .filter_map(|open| open.update(cx, |_, window, _| window.bounds().origin).ok())
        .collect()
}

fn beside(
    bounds: Bounds<Pixels>,
    taken: &[Point<Pixels>],
) -> Bounds<Pixels> {
    let mut origin = bounds.origin;
    while taken.contains(&origin) {
        origin += point(STEP, STEP);
    }
    Bounds { origin, ..bounds }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(
        x: f32,
        y: f32,
    ) -> Bounds<Pixels> {
        Bounds {
            origin: point(px(x), px(y)),
            size: size(px(900.0), px(580.0)),
        }
    }

    #[test]
    fn a_window_never_opens_exactly_on_another() {
        let taken = [at(100.0, 80.0).origin, at(124.0, 104.0).origin];
        assert_eq!(beside(at(100.0, 80.0), &taken), at(148.0, 128.0));
        assert_eq!(beside(at(101.0, 80.0), &taken), at(101.0, 80.0));
    }
}
