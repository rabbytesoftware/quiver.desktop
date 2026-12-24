use std::cell::Cell;
use std::time::Instant;

use quiver_platform::macos::{HostView, LoadWatch, PageHolder, PageUi, Watching, WatchingUi};
use quiver_platform::placement::Frame;
use wry::{WebView, WebViewBuilder, WebViewExtMacOS as _};

use crate::services::arrow_windows::embedded::page::curtain::Curtain;
use crate::services::arrow_windows::embedded::page::frame::PageFrame;
use crate::services::arrow_windows::embedded::page::look::PageLook;
use crate::services::arrow_windows::embedded::page::PageGate;
use crate::services::arrow_windows::embedded::parent::ParentHandle;

pub(in super::super) struct NativePage {
    view: WebView,
    holder: PageHolder,
    curtain: Cell<Curtain>,
    _load: Option<Watching>,
    ui: Option<WatchingUi>,
}

impl NativePage {
    pub fn open(
        parent: &ParentHandle,
        builder: WebViewBuilder,
        look: PageLook,
        gate: PageGate,
    ) -> Result<Self, String> {
        let holder = HostView::of(parent)
            .and_then(PageHolder::inside)
            .ok_or("the window has no view for a page")?;
        let listener = gate.clone();
        let navigation = gate.clone();
        let view = builder
            .with_navigation_handler(move |link| navigation.stays(link, Instant::now()))
            .with_ipc_handler(move |message| {
                listener.hears(&message.uri().to_string(), message.into_body());
            })
            .with_visible(false)
            .with_focused(false)
            .build_as_child(&holder)
            .map_err(|error| error.to_string())?;
        let web = view.webview();
        holder.fill_with(&web);
        let loading = gate.clone();
        let load = LoadWatch::on(&web, move || loading.has_drawn());
        let speaker = gate.speaker();
        let ui = PageUi::on(&web, speaker, move || gate.has_closed());
        let page = Self {
            view,
            holder,
            curtain: Cell::default(),
            _load: load,
            ui,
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
        scale: f32,
    ) {
        let scale = f64::from(scale);
        self.holder.place(Frame {
            x: frame.x / scale,
            y: frame.y / scale,
            width: frame.width / scale,
            height: frame.height / scale,
        });
    }

    pub fn show(&self) {
        self.holder.show();
    }

    pub fn hide(&self) {
        self.holder.hide();
    }

    pub fn wear(
        &self,
        look: PageLook,
    ) {
        self.holder.paint(look.before_it_draws);
        self.holder.wear(look.tone);
    }

    pub fn give_keys(&self) {
        let mut curtain = self.curtain.get();
        if curtain.asks_for_keys() {
            self.holder.give_keys_to(&self.view.webview());
        }
        self.curtain.set(curtain);
    }

    pub fn draw(&self) {
        let mut curtain = self.curtain.get();
        let keys = curtain.opens();
        self.curtain.set(curtain);
        if let Err(error) = self.view.set_visible(true) {
            log::warn!("an arrow's page stays hidden: {error}");
        }
        if keys {
            self.holder.give_keys_to(&self.view.webview());
        }
    }
}

impl Drop for NativePage {
    fn drop(&mut self) {
        if let Some(ui) = &self.ui {
            ui.end_dialogs();
        }
    }
}
