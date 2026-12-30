use std::cell::RefCell;
use std::collections::HashMap;
use std::os::fd::AsRawFd as _;
use std::rc::Rc;

use gtk::gdk::{self, EventMask};
use gtk::glib::object::ObjectExt as _;
use gtk::glib::prelude::Cast as _;
use gtk::glib::{self, ControlFlow, WeakRef};
use gtk::prelude::{GtkWindowExt as _, WidgetExt as _};
use quiver_platform::linux::{FocusChange, InputFocus};
use webkit2gtk::WebView;

const KEYS: EventMask = EventMask::KEY_PRESS_MASK.union(EventMask::KEY_RELEASE_MASK);
const GAINED: &str = "focus-in-event";
const LOST: &str = "focus-out-event";

pub(super) struct PageFocus {
    focus: InputFocus,
    pages: RefCell<HashMap<u32, WeakRef<WebView>>>,
}

impl PageFocus {
    pub fn start() -> Option<Rc<Self>> {
        let focus = InputFocus::connect()
            .inspect_err(|error| log::warn!("arrows' pages cannot take the keyboard: {error}"))
            .ok()?;
        let connection = focus.as_raw_fd();
        let shared = Rc::new(Self {
            focus,
            pages: RefCell::default(),
        });
        let watched = Rc::downgrade(&shared);
        glib::unix_fd_add_local(connection, glib::IOCondition::IN, move |_, _| {
            let Some(shared) = watched.upgrade() else {
                return ControlFlow::Break;
            };
            shared.follow();
            ControlFlow::Continue
        });
        Some(shared)
    }

    pub fn add(
        &self,
        page: u32,
        view: &WebView,
    ) -> quiver_platform::Result<()> {
        self.focus.follow(page)?;
        self.pages.borrow_mut().insert(page, view.downgrade());
        let_go(view);
        Ok(())
    }

    pub fn forget(
        &self,
        page: u32,
    ) {
        self.pages.borrow_mut().remove(&page);
    }

    fn view(
        &self,
        page: u32,
    ) -> Option<WebView> {
        self.pages.borrow().get(&page).and_then(WeakRef::upgrade)
    }

    pub fn give_to(
        &self,
        page: u32,
    ) {
        let Some(view) = self.view(page) else {
            return;
        };
        take_up(&view);
        focus_within(&view);
        if let Some(display) = gdk::Display::default() {
            display.sync();
        }
        if let Err(error) = self.focus.give_to(page) {
            log::warn!("an arrow's page did not get the keyboard: {error}");
        }
        self.follow();
    }

    fn follow(&self) {
        for change in self.focus.changes() {
            match change {
                FocusChange::Gained(page) => self.changed(page, take_up, GAINED),
                FocusChange::Lost(page) => self.changed(page, let_go, LOST),
            }
        }
    }

    fn changed(
        &self,
        page: u32,
        keys: fn(&WebView),
        signal: &str,
    ) {
        let Some(view) = self.view(page) else {
            return;
        };
        keys(&view);
        tell_window(&view, signal);
    }
}

fn take_up(view: &WebView) {
    if let Some(window) = view.window() {
        window.set_events(window.events() | KEYS);
    }
}

fn let_go(view: &WebView) {
    if let Some(window) = view.window() {
        window.set_events(window.events() - KEYS);
    }
}

fn focus_within(view: &WebView) {
    let widget: &gtk::Widget = view.upcast_ref();
    let already = view
        .toplevel()
        .and_then(|top| top.downcast::<gtk::Window>().ok())
        .and_then(|window| window.focused_widget())
        .is_some_and(|focused| focused.is_ancestor(widget));
    if !already {
        view.grab_focus();
    }
}

fn tell_window(
    view: &WebView,
    signal: &str,
) {
    let Some(window) = view.toplevel() else {
        return;
    };
    let event = gdk::Event::new(gdk::EventType::FocusChange);
    window.emit_by_name::<bool>(signal, &[&event]);
}
