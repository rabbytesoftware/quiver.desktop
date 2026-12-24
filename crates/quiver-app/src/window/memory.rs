use std::rc::Rc;

use gpui::{
    point, px, size, App, Bounds, DisplayId, Pixels, PlatformDisplay, Window, WindowBounds,
};
use quiver_platform::placement::{Frame, Place, SavedWindow, Screen, SeenWindow, Sizes};
use quiver_state::persistence::KeyValueStore;

pub(super) struct Opening {
    pub bounds: WindowBounds,
    pub display: Option<DisplayId>,
}

pub(super) fn read(
    store: &dyn KeyValueStore,
    key: &str,
) -> Option<SavedWindow> {
    let saved = store.get(key).ok().flatten()?;
    serde_json::from_str(&saved).ok()
}

pub(super) fn write(
    store: &dyn KeyValueStore,
    key: &str,
    saved: &SavedWindow,
) {
    let written = serde_json::to_string(saved)
        .map_err(|error| error.to_string())
        .and_then(|value| store.set(key, &value));
    if let Err(error) = written {
        log::warn!("could not save where the window is: {error}");
    }
}

pub(super) fn opening(
    saved: Option<&SavedWindow>,
    sizes: Sizes,
    cx: &App,
) -> Opening {
    let displays = displays(cx);
    let screens: Vec<Screen> = displays.iter().map(screen_of).collect();
    let Some(place) = Place::of(saved, &screens, sizes) else {
        let (width, height) = sizes.first;
        let first = size(px(width as f32), px(height as f32));
        return Opening {
            bounds: WindowBounds::Windowed(Bounds::centered(None, first, cx)),
            display: None,
        };
    };
    let bounds = bounds_of(place.frame);
    Opening {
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

pub(super) fn after(
    before: Option<SavedWindow>,
    window: &Window,
    cx: &App,
) -> Option<SavedWindow> {
    let Some(display) = window.display(cx) else {
        return before;
    };
    SavedWindow::after(before, name_of(&display), seen(window))
}

fn seen(window: &Window) -> SeenWindow {
    match window.window_bounds() {
        WindowBounds::Fullscreen(_) => SeenWindow::FullScreen,
        WindowBounds::Maximized(bounds) => SeenWindow::Maximized(frame_of(bounds)),
        WindowBounds::Windowed(bounds) if window.is_maximized() => {
            SeenWindow::Maximized(frame_of(bounds))
        }
        WindowBounds::Windowed(bounds) => SeenWindow::Free(frame_of(bounds)),
    }
}

fn displays(cx: &App) -> Vec<Rc<dyn PlatformDisplay>> {
    let primary = cx.primary_display();
    let first = primary.as_ref().map(|display| display.id());
    let others = cx
        .displays()
        .into_iter()
        .filter(|display| Some(display.id()) != first);
    primary.clone().into_iter().chain(others).collect()
}

fn screen_of(display: &Rc<dyn PlatformDisplay>) -> Screen {
    Screen {
        name: name_of(display),
        frame: frame_of(display.bounds()),
    }
}

fn name_of(display: &Rc<dyn PlatformDisplay>) -> String {
    display.uuid().map_or_else(
        |_| u32::from(display.id()).to_string(),
        |uuid| uuid.to_string(),
    )
}

fn frame_of(bounds: Bounds<Pixels>) -> Frame {
    Frame {
        x: f64::from(bounds.origin.x),
        y: f64::from(bounds.origin.y),
        width: f64::from(bounds.size.width),
        height: f64::from(bounds.size.height),
    }
}

fn bounds_of(frame: Frame) -> Bounds<Pixels> {
    Bounds {
        origin: point(px(frame.x as f32), px(frame.y as f32)),
        size: size(px(frame.width as f32), px(frame.height as f32)),
    }
}

#[cfg(test)]
mod tests {
    use quiver_state::persistence::InMemoryKeyValueStore;

    use super::*;

    const KEY: &str = "window";

    #[test]
    fn what_was_written_is_read_back() {
        let store = InMemoryKeyValueStore::default();
        assert_eq!(read(&store, KEY), None);
        let saved = SavedWindow {
            screen: "desk".to_owned(),
            frame: frame_of(bounds_of(Frame {
                x: 12.0,
                y: 34.0,
                width: 900.0,
                height: 700.0,
            })),
            maximized: true,
        };
        write(&store, KEY, &saved);
        assert_eq!(read(&store, KEY), Some(saved));
    }

    #[test]
    fn a_value_nobody_can_read_is_no_place() {
        let store = InMemoryKeyValueStore::default();
        store.set(KEY, "{\"screen\":1}").unwrap();
        assert_eq!(read(&store, KEY), None);
    }
}
