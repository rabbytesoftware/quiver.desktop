use std::rc::Rc;

use gtk::glib::prelude::Cast as _;
use gtk::glib::Propagation;
use gtk::prelude::WidgetExt as _;
use webkit2gtk::WebView;

use super::page_focus::PageFocus;

thread_local! {
    static FOCUS: Option<Rc<PageFocus>> = PageFocus::start();
}

pub(super) struct Keyboard {
    focus: Rc<PageFocus>,
    page: u32,
}

impl Keyboard {
    pub fn of(view: &WebView) -> Option<Self> {
        let focus = FOCUS.with(Clone::clone)?;
        let page = x11_window_of(view)?;
        if let Err(error) = focus.add(page, view) {
            log::warn!("an arrow's page cannot follow the keyboard: {error}");
            return None;
        }
        let pressed = focus.clone();
        view.connect_button_press_event(move |_, _| {
            pressed.give_to(page);
            Propagation::Proceed
        });
        Some(Self { focus, page })
    }

    pub fn claim(&self) {
        self.focus.give_to(self.page);
    }
}

impl Drop for Keyboard {
    fn drop(&mut self) {
        self.focus.forget(self.page);
    }
}

fn x11_window_of(view: &WebView) -> Option<u32> {
    let window = view.window()?.downcast::<gdkx11::X11Window>().ok()?;
    u32::try_from(window.xid()).ok()
}
