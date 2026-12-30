mod dialogs;
mod downloads;
mod text;

use std::cell::Cell;
use std::rc::Rc;

use quiver_platform::{Colour, Tone};
use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2AcceleratorKeyPressedEventArgs, ICoreWebView2WebMessageReceivedEventArgs,
    COREWEBVIEW2_KEY_EVENT_KIND, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
};
use webview2_com::{
    take_pwstr, AcceleratorKeyPressedEventHandler, WebMessageReceivedEventHandler,
    WindowCloseRequestedEventHandler,
};
use windows::core::PWSTR;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VIRTUAL_KEY, VK_CONTROL, VK_MENU, VK_SHIFT,
};
use wry::dpi::{PhysicalPosition, PhysicalSize};
use wry::{Rect, Theme, WebView, WebViewBuilder, WebViewExtWindows as _, RGBA};

use crate::services::arrow_windows::embedded::page::chords::{chord, Held};
use crate::services::arrow_windows::embedded::page::frame::PageFrame;
use crate::services::arrow_windows::embedded::page::look::{PageLook, BLANK_PAGE};
use crate::services::arrow_windows::embedded::page::{DownloadDesk, PageGate};
use crate::services::arrow_windows::embedded::parent::ParentHandle;
use dialogs::Dialogs;
use downloads::hear_downloads;

pub(in super::super) struct NativePage {
    view: WebView,
    drawn: Cell<bool>,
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
            .with_background_color(rgba(look.before_it_draws))
            .with_on_page_load_handler(move |event, _| {
                if matches!(event, wry::PageLoadEvent::Finished) {
                    loading.has_drawn();
                }
            })
            .build_as_child(parent)
            .map_err(|error| error.to_string())?;
        hear_chords(&view, gate.clone());
        hear_messages(&view, gate.clone());
        hear_close(&view, gate.clone());
        let window = window_of(parent).ok_or("the page's window isn't one of Windows")?;
        let dialogs = Dialogs::of(&view, window, gate).map_err(|error| error.to_string())?;
        let page = Self {
            view,
            drawn: Cell::new(false),
            dialogs,
        };
        page.wear(look);
        Ok(page)
    }

    pub fn web(&self) -> &WebView {
        &self.view
    }

    pub fn answer_dialog(
        &self,
        given: Option<String>,
    ) {
        self.dialogs.answer(given);
    }

    pub fn hear_downloads(
        &self,
        desk: &DownloadDesk,
    ) -> Result<(), String> {
        hear_downloads(&self.view, desk.clone()).map_err(|error| error.to_string())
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

impl Drop for NativePage {
    fn drop(&mut self) {
        self.dialogs.end();
    }
}

fn window_of(parent: &ParentHandle) -> Option<isize> {
    match parent.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(window) => Some(window.hwnd.get()),
        _ => None,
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
    gate: PageGate,
) {
    let handler = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else {
            return Ok(());
        };
        if let Some(chord) = pressed_chord(&args)? {
            unsafe { args.SetHandled(true)? };
            gate.presses(chord);
        }
        Ok(())
    }));
    let mut token = 0;
    let heard = unsafe {
        view.controller()
            .add_AcceleratorKeyPressed(&handler, &mut token)
    };
    if let Err(error) = heard {
        log::warn!("Quiver's shortcuts do not work inside an arrow's page: {error}");
    }
}

fn pressed_chord(
    args: &ICoreWebView2AcceleratorKeyPressedEventArgs
) -> windows::core::Result<Option<&'static str>> {
    let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
    let mut key = 0;
    unsafe {
        args.KeyEventKind(&mut kind)?;
        args.VirtualKey(&mut key)?;
    }
    if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN {
        return Ok(None);
    }
    Ok(char::from_u32(key).and_then(|key| chord(key, held())))
}

fn hear_messages(
    view: &WebView,
    gate: PageGate,
) {
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
        if let Some(args) = args {
            let (from, json) = message_of(&args)?;
            gate.hears(&from, json);
        }
        Ok(())
    }));
    let mut token = 0;
    let heard = unsafe { view.webview().add_WebMessageReceived(&handler, &mut token) };
    if let Err(error) = heard {
        log::warn!("Quiver does not hear an arrow's page: {error}");
    }
}

fn message_of(
    args: &ICoreWebView2WebMessageReceivedEventArgs
) -> windows::core::Result<(String, String)> {
    let mut from = PWSTR::null();
    let mut json = PWSTR::null();
    unsafe {
        args.Source(&mut from)?;
        args.TryGetWebMessageAsString(&mut json)?;
    }
    Ok((take_pwstr(from), take_pwstr(json)))
}

fn hear_close(
    view: &WebView,
    gate: PageGate,
) {
    let handler = WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
        gate.has_closed();
        Ok(())
    }));
    let mut token = 0;
    let heard = unsafe {
        view.webview()
            .add_WindowCloseRequested(&handler, &mut token)
    };
    if let Err(error) = heard {
        log::warn!("an arrow's page cannot close its own window: {error}");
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
