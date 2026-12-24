use std::cell::Cell;
use std::sync::Arc;

use quiver_platform::{Colour, Tone};
use webview2_com::AcceleratorKeyPressedEventHandler;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_KEY_EVENT_KIND, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VIRTUAL_KEY, VK_CONTROL, VK_MENU, VK_SHIFT,
};
use wry::dpi::{PhysicalPosition, PhysicalSize};
use wry::{Rect, Theme, WebView, WebViewBuilder, WebViewExtWindows as _, RGBA};

use super::PageEars;
use crate::services::arrow_windows::embedded::chords::{chord, Held};
use crate::services::arrow_windows::embedded::frame::PageFrame;
use crate::services::arrow_windows::embedded::look::{PageLook, BLANK_PAGE};
use crate::services::arrow_windows::embedded::parent::ParentHandle;

pub(in super::super) struct NativePage {
    view: WebView,
    drawn: Cell<bool>,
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
            .with_background_color(rgba(look.before_it_draws))
            .with_on_page_load_handler(move |event, _| {
                if matches!(event, wry::PageLoadEvent::Finished) {
                    drawn();
                }
            })
            .build_as_child(parent)
            .map_err(|error| error.to_string())?;
        if let Some(hear) = ears.chord {
            hear_chords(&view, hear);
        }
        let page = Self {
            view,
            drawn: Cell::new(false),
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
        let theme = match look.tone {
            Tone::Light => Theme::Light,
            Tone::Dark => Theme::Dark,
        };
        log_failure("given its light or dark", self.view.set_theme(theme));
        if !self.drawn.get() {
            self.paint(look.before_it_draws);
        }
    }

    pub fn give_keys(&self) {
        log_failure("given the keyboard", self.view.focus());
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
        log_failure("painted", self.view.set_background_color(rgba(colour)));
    }
}

fn rgba(colour: Colour) -> RGBA {
    (colour.red, colour.green, colour.blue, u8::MAX)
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
    view: &WebView,
    hear: Arc<dyn Fn(&'static str)>,
) {
    let handler = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
        let mut key = 0;
        unsafe {
            args.KeyEventKind(&mut kind)?;
            args.VirtualKey(&mut key)?;
        }
        if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN {
            return Ok(());
        }
        let Some(chord) = char::from_u32(key).and_then(|key| chord(key, held())) else {
            return Ok(());
        };
        unsafe { args.SetHandled(true)? };
        hear(chord);
        Ok(())
    }));
    let mut token = 0;
    if let Err(error) = unsafe {
        view.controller()
            .add_AcceleratorKeyPressed(&handler, &mut token)
    } {
        log::warn!("Quiver's shortcuts do not work inside an arrow's page: {error}");
    }
}

fn held() -> Held {
    let is_down = |key: VIRTUAL_KEY| unsafe { GetKeyState(i32::from(key.0)) } < 0;
    Held {
        control: is_down(VK_CONTROL),
        alt: is_down(VK_MENU),
        shift: is_down(VK_SHIFT),
    }
}
