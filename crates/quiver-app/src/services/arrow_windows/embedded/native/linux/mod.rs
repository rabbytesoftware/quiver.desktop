mod dialogs;
mod downloads;
mod keyboard;
mod navigation;
mod page_focus;

use std::cell::Cell;
use std::rc::Rc;

use gtk::gdk;
use gtk::glib::prelude::{ObjectExt as _, ToValue as _};
use gtk::glib::Value;
use quiver_platform::Colour;
use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
use webkit2gtk::{UserContentManagerExt as _, WebViewExt as _};
use wry::dpi::{PhysicalPosition, PhysicalSize};
use wry::{Rect, WebView, WebViewBuilder, WebViewExtUnix as _};

use crate::services::arrow_windows::embedded::page::chords::{chord, Held};
use crate::services::arrow_windows::embedded::page::frame::PageFrame;
use crate::services::arrow_windows::embedded::page::look::{PageLook, BLANK_PAGE};
use crate::services::arrow_windows::embedded::page::{DownloadDesk, PageGate};
use crate::services::arrow_windows::embedded::parent::ParentHandle;
use crate::services::gtk_thread;
use dialogs::Dialogs;
use downloads::hear_downloads;
use keyboard::Keyboard;
use navigation::steer;

const KEY_PRESSED: &str = "key-press-event";
const MESSAGES: &str = "ipc";

pub(in super::super) struct NativePage {
    view: WebView,
    drawn: Cell<bool>,
    keyboard: Option<Keyboard>,
    dialogs: Rc<Dialogs>,
}

impl NativePage {
    pub fn open(
        parent: &ParentHandle,
        builder: WebViewBuilder,
        look: PageLook,
        gate: PageGate,
    ) -> Result<Self, String> {
        let loading = gate.clone();
        let view = builder
            .with_focused(false)
            .with_on_page_load_handler(move |event, _| {
                if matches!(event, wry::PageLoadEvent::Finished) {
                    loading.has_drawn();
                }
            })
            .build_as_child(parent)
            .map_err(|error| error.to_string())?;
        let web = view.webview();
        hear_chords(&web, gate.clone());
        let keyboard = Keyboard::of(&web);
        hear_messages(&web, gate.clone());
        steer(&web, gate.clone());
        let dialogs = Dialogs::on(&web, x11_window_of(parent), gate.speaker());
        web.connect_close(move |_| gate.has_closed());
        let page = Self {
            view,
            drawn: Cell::new(false),
            keyboard,
            dialogs,
        };
        page.wear(look);
        Ok(page)
    }

    pub fn web(&self) -> &WebView {
        &self.view
    }

    pub fn hear_downloads(
        &self,
        desk: &DownloadDesk,
    ) -> Result<(), String> {
        hear_downloads(&self.view, desk.clone())
    }

    pub fn place(
        &self,
        frame: PageFrame,
        _: f32,
    ) {
        let bounds = Rect {
            position: PhysicalPosition::new(frame.x, frame.y).into(),
            size: PhysicalSize::new(frame.width, frame.height).into(),
        };
        log_failure("placed", self.view.set_bounds(bounds));
    }

    pub fn wear(
        &self,
        look: PageLook,
    ) {
        gtk_thread::wear(look.tone);
        if !self.drawn.get() {
            self.paint(look.before_it_draws);
        }
    }

    pub fn give_keys(&self) {
        match &self.keyboard {
            Some(keyboard) => keyboard.claim(),
            None => log_failure("given the keyboard", self.view.focus()),
        }
    }

    pub fn draw(&self) {
        if !self.drawn.replace(true) {
            self.paint(BLANK_PAGE);
        }
    }

    fn paint(
        &self,
        colour: Colour,
    ) {
        let [red, green, blue] = colour.fractions();
        self.view
            .webview()
            .set_background_color(&gdk::RGBA::new(red, green, blue, 1.0));
    }
}

impl Drop for NativePage {
    fn drop(&mut self) {
        self.dialogs.end();
    }
}

fn x11_window_of(parent: &ParentHandle) -> Option<u32> {
    match parent.window_handle().ok()?.as_raw() {
        RawWindowHandle::Xlib(window) => u32::try_from(window.window).ok(),
        _ => None,
    }
}

fn log_failure(
    done: &str,
    outcome: wry::Result<()>,
) {
    if let Err(error) = outcome {
        log::warn!("an arrow's page could not be {done}: {error}");
    }
}

fn hear_messages(
    view: &webkit2gtk::WebView,
    gate: PageGate,
) {
    let Some(manager) = view.user_content_manager() else {
        log::warn!("Quiver does not hear an arrow's page: it has no messages");
        return;
    };
    let page = view.downgrade();
    manager.connect_script_message_received(Some(MESSAGES), move |_, message| {
        let from = page.upgrade().and_then(|page| page.uri());
        if let (Some(from), Some(json)) = (from, message.js_value()) {
            gate.hears(&from, json.to_string());
        }
    });
}

fn hear_chords(
    view: &webkit2gtk::WebView,
    gate: PageGate,
) {
    view.connect_local(KEY_PRESSED, true, move |values| {
        let chord = pressed_chord(values);
        if let Some(chord) = chord {
            gate.presses(chord);
        }
        Some(chord.is_some().to_value())
    });
}

fn pressed_chord(values: &[Value]) -> Option<&'static str> {
    let event = values.get(1)?.get::<gdk::Event>().ok()?;
    let event = event.downcast::<gdk::EventKey>().ok()?;
    chord(event.keyval().to_unicode()?, held(event.state()))
}

fn held(state: gdk::ModifierType) -> Held {
    Held {
        control: state.contains(gdk::ModifierType::CONTROL_MASK),
        alt: state.contains(gdk::ModifierType::MOD1_MASK),
        shift: state.contains(gdk::ModifierType::SHIFT_MASK),
    }
}
