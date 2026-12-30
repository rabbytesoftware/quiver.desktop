use std::rc::Rc;

use gpui::{point, px, size, App, Bounds, Pixels, PlatformDisplay, Point, Window, WindowBounds};
use quiver_platform::placement::{Frame, SavedWindow, Screen, SeenWindow};

use super::screen_spaces::ScreenSpaces;

pub(in super::super) fn after(
    before: Option<SavedWindow>,
    origin: Option<Point<Pixels>>,
    window: &Window,
    cx: &App,
) -> Option<SavedWindow> {
    let Some(display) = window.display(cx) else {
        return before;
    };
    SavedWindow::after(before, name_of(&display), seen(window, origin))
}

fn seen(
    window: &Window,
    origin: Option<Point<Pixels>>,
) -> SeenWindow {
    match window.window_bounds() {
        WindowBounds::Fullscreen(_) => SeenWindow::FullScreen,
        WindowBounds::Maximized(bounds) => SeenWindow::Maximized(frame_of(bounds)),
        WindowBounds::Windowed(bounds) if window.is_maximized() => {
            SeenWindow::Maximized(frame_of(bounds))
        }
        WindowBounds::Windowed(bounds) => {
            let origin = origin.unwrap_or(bounds.origin);
            SeenWindow::Free(frame_of(Bounds { origin, ..bounds }))
        }
    }
}

pub(super) fn displays(cx: &App) -> Vec<Rc<dyn PlatformDisplay>> {
    let primary = cx.primary_display();
    let first = primary.as_ref().map(|display| display.id());
    let others = cx
        .displays()
        .into_iter()
        .filter(|display| Some(display.id()) != first);
    primary.clone().into_iter().chain(others).collect()
}

pub(super) fn screen_of(
    display: &Rc<dyn PlatformDisplay>,
    cx: &App,
) -> Screen {
    let whole = frame_of(display.bounds());
    Screen {
        name: name_of(display),
        whole,
        space: ScreenSpaces::of(u32::from(display.id()), whole, cx),
    }
}

pub(super) fn name_of(display: &Rc<dyn PlatformDisplay>) -> String {
    display.uuid().map_or_else(
        |_| u32::from(display.id()).to_string(),
        |uuid| uuid.to_string(),
    )
}

pub(super) fn bounds_of(frame: Frame) -> Bounds<Pixels> {
    Bounds {
        origin: point(px(frame.x as f32), px(frame.y as f32)),
        size: size(px(frame.width as f32), px(frame.height as f32)),
    }
}

fn frame_of(bounds: Bounds<Pixels>) -> Frame {
    Frame {
        x: f64::from(bounds.origin.x),
        y: f64::from(bounds.origin.y),
        width: f64::from(bounds.size.width),
        height: f64::from(bounds.size.height),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_and_a_window_s_bounds_are_the_same_place() {
        let frame = Frame {
            x: -12.0,
            y: 34.0,
            width: 900.0,
            height: 700.0,
        };
        let bounds = bounds_of(frame);
        assert_eq!(bounds.origin, point(px(-12.0), px(34.0)));
        assert_eq!(bounds.size, size(px(900.0), px(700.0)));
        assert_eq!(frame_of(bounds), frame);
    }
}
