use objc2::{MainThreadMarker, MainThreadOnly as _};
use objc2_app_kit::{NSAppearanceCustomization as _, NSAutoresizingMaskOptions, NSView};
use objc2_core_graphics::CGColor;
use objc2_foundation::{NSPoint, NSRect, NSSize};
use raw_window_handle::{HandleError, HasWindowHandle, WindowHandle};

use super::host_view::HostView;
use super::page_keys::{give_keys_back, let_pages_have_keys};
use super::tone::appearance_of;
use crate::placement::Frame;
use crate::{Colour, Tone};

const OPAQUE: f64 = 1.0;
const FILLS: NSAutoresizingMaskOptions =
    NSAutoresizingMaskOptions::ViewWidthSizable.union(NSAutoresizingMaskOptions::ViewHeightSizable);

#[derive(Debug)]
pub struct PageHolder {
    host: HostView,
    holder: HostView,
}

impl PageHolder {
    pub fn inside(host: HostView) -> Option<Self> {
        let main_thread = MainThreadMarker::new()?;
        let view = NSView::initWithFrame(NSView::alloc(main_thread), NSRect::ZERO);
        view.setWantsLayer(true);
        view.setAutoresizingMask(FILLS);
        host.view().addSubview(&view);
        let_pages_have_keys(&host);
        Some(Self {
            host,
            holder: HostView::wrapping(view),
        })
    }

    pub fn fill_with(
        &self,
        page: &NSView,
    ) {
        page.setFrame(self.holder.view().bounds());
        page.setAutoresizingMask(FILLS);
    }

    pub fn give_keys_to(
        &self,
        page: &NSView,
    ) {
        if let Some(window) = self.host.window() {
            window.makeFirstResponder(Some(page));
        }
    }

    pub fn paint(
        &self,
        colour: Colour,
    ) {
        let Some(layer) = self.holder.view().layer() else {
            return;
        };
        let [red, green, blue] = colour.fractions();
        let colour = CGColor::new_srgb(red, green, blue, OPAQUE);
        layer.setBackgroundColor(Some(&colour));
    }

    pub fn wear(
        &self,
        tone: Tone,
    ) {
        self.holder
            .view()
            .setAppearance(appearance_of(tone).as_deref());
    }

    pub fn place(
        &self,
        frame: Frame,
    ) {
        let host = self.host.view();
        let unflipped = (!host.isFlipped()).then(|| host.bounds().size.height);
        let origin = NSPoint::new(frame.x, from_bottom(frame, unflipped));
        let size = NSSize::new(frame.width, frame.height);
        self.holder.view().setFrame(NSRect::new(origin, size));
    }

    pub fn show(&self) {
        self.holder.view().setHidden(false);
    }

    pub fn hide(&self) {
        give_keys_back(&self.host);
        self.holder.view().setHidden(true);
    }
}

impl HasWindowHandle for PageHolder {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.holder.window_handle()
    }
}

impl Drop for PageHolder {
    fn drop(&mut self) {
        give_keys_back(&self.host);
        self.holder.view().removeFromSuperview();
    }
}

fn from_bottom(
    frame: Frame,
    host_height: Option<f64>,
) -> f64 {
    host_height.map_or(frame.y, |height| height - frame.y - frame.height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_measured_from_the_bottom_of_a_view_that_is_not_flipped() {
        let frame = Frame {
            x: 0.0,
            y: 46.0,
            width: 800.0,
            height: 554.0,
        };
        assert_eq!(from_bottom(frame, Some(600.0)), 0.0);
        assert_eq!(from_bottom(frame, Some(700.0)), 100.0);
        assert_eq!(from_bottom(frame, None), 46.0);
    }
}
