use std::cell::Cell;
use std::sync::Arc;

use gtk::gdk;
use gtk::glib::prelude::{ObjectExt as _, ToValue as _};
use gtk::glib::Propagation;
use quiver_platform::Colour;
use webkit2gtk::WebViewExt as _;
use wry::dpi::{PhysicalPosition, PhysicalSize};
use wry::{Rect, WebView, WebViewBuilder, WebViewExtUnix as _};

use super::linux_keyboard::Keyboard;
use super::PageEars;
use crate::services::arrow_windows::embedded::chords::{chord, Held};
use crate::services::arrow_windows::embedded::frame::PageFrame;
use crate::services::arrow_windows::embedded::look::{PageLook, BLANK_PAGE};
use crate::services::arrow_windows::embedded::parent::ParentHandle;
use crate::services::gtk_thread;

const KEY_PRESSED: &str = "key-press-event";

pub(in super::super) struct NativePage {
    view: WebView,
    drawn: Cell<bool>,
    keyboard: Option<Keyboard>,
}

impl NativePage {
    pub fn open(
        parent: &ParentHandle,
        builder: WebViewBuilder,
        look: PageLook,
        ears: PageEars,
    ) -> Result<Self, String> {
        let drawn = ears.drawn;
        let view = builder
            .with_focused(false)
            .with_on_page_load_handler(move |event, _| {
                if matches!(event, wry::PageLoadEvent::Finished) {
                    drawn();
                }
            })
            .build_as_child(parent)
            .map_err(|error| error.to_string())?;
        let keyboard = ears.chord.and_then(|hear| {
            hear_chords(&view.webview(), hear);
            Keyboard::of(&view.webview())
        });
        let page = Self {
            view,
            drawn: Cell::new(false),
            keyboard,
        };
        page.wear(look);
        Ok(page)
    }

    pub fn web(&self) -> &WebView {
        &self.view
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

    pub fn show(&self) {
        log_failure("shown", self.view.set_visible(true));
    }

    pub fn hide(&self) {
        log_failure("hidden", self.view.set_visible(false));
        self.view.focus_parent().ok();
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

fn log_failure(
    done: &str,
    outcome: wry::Result<()>,
) {
    if let Err(error) = outcome {
        log::warn!("an arrow's page could not be {done}: {error}");
    }
}

fn hear_chords(
    view: &webkit2gtk::WebView,
    hear: Arc<dyn Fn(&'static str)>,
) {
    view.connect_local(KEY_PRESSED, true, move |values| {
        let event = values
            .get(1)
            .and_then(|value| value.get::<gdk::Event>().ok());
        let pressed = event
            .and_then(|event| event.downcast::<gdk::EventKey>().ok())
            .and_then(|event| {
                event
                    .keyval()
                    .to_unicode()
                    .and_then(|key| chord(key, held(event.state())))
            });
        let outcome = match pressed {
            Some(chord) => {
                hear(chord);
                Propagation::Stop
            }
            None => Propagation::Proceed,
        };
        Some(outcome.is_stop().to_value())
    });
}

fn held(state: gdk::ModifierType) -> Held {
    Held {
        control: state.contains(gdk::ModifierType::CONTROL_MASK),
        alt: state.contains(gdk::ModifierType::MOD1_MASK),
        shift: state.contains(gdk::ModifierType::SHIFT_MASK),
    }
}
