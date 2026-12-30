use objc2::MainThreadMarker;
use objc2_app_kit::NSScreen;
use objc2_foundation::{ns_string, NSNumber, NSRect};

use crate::placement::{Edges, Frame, Space};
use crate::{Error, Result};

pub fn space_of(
    display: u32,
    _: Frame,
) -> Result<Space> {
    let failed = |reason: &str| Error::WindowPlace(reason.to_owned());
    let main_thread =
        MainThreadMarker::new().ok_or_else(|| failed("asked away from the main thread"))?;
    let screens = NSScreen::screens(main_thread);
    let screen = screens
        .iter()
        .find(|screen| number_of(screen) == Some(display))
        .ok_or_else(|| failed("the screen is gone"))?;
    Ok(Space {
        work_area: Some(from_the_top_left(screen.visibleFrame(), screen.frame())),
        around: Edges::default(),
    })
}

fn number_of(screen: &NSScreen) -> Option<u32> {
    let number = screen
        .deviceDescription()
        .objectForKey(ns_string!("NSScreenNumber"))?;
    let number = number.downcast::<NSNumber>().ok()?;
    Some(number.unsignedIntValue())
}

fn from_the_top_left(
    visible: NSRect,
    screen: NSRect,
) -> Frame {
    let top = screen.origin.y + screen.size.height;
    Frame {
        x: visible.origin.x - screen.origin.x,
        y: top - visible.origin.y - visible.size.height,
        width: visible.size.width,
        height: visible.size.height,
    }
}

#[cfg(test)]
mod tests {
    use objc2_foundation::{NSPoint, NSSize};

    use super::*;

    fn rect(
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    ) -> NSRect {
        NSRect::new(NSPoint::new(x, y), NSSize::new(width, height))
    }

    #[test]
    fn the_visible_frame_counts_from_the_top_left_of_its_own_screen() {
        let screen = rect(-1280.0, 100.0, 1280.0, 800.0);
        let visible = rect(-1280.0, 170.0, 1280.0, 705.0);
        let wanted = Frame {
            x: 0.0,
            y: 25.0,
            width: 1280.0,
            height: 705.0,
        };
        assert_eq!(from_the_top_left(visible, screen), wanted);
    }
}
