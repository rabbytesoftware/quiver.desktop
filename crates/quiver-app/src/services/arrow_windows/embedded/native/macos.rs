use std::cell::Cell;

use quiver_platform::macos::{HostView, LoadWatch, PageHolder, Watching};
use quiver_platform::placement::Frame;
use wry::{WebView, WebViewBuilder, WebViewExtMacOS as _};

use super::PageEars;
use crate::services::arrow_windows::embedded::curtain::Curtain;
use crate::services::arrow_windows::embedded::frame::PageFrame;
use crate::services::arrow_windows::embedded::look::PageLook;
use crate::services::arrow_windows::embedded::parent::ParentHandle;

pub(in super::super) struct NativePage {
    view: WebView,
    holder: PageHolder,
    curtain: Cell<Curtain>,
    _watch: Option<Watching>,
}

impl NativePage {
    pub fn open(
        parent: &ParentHandle,
        builder: WebViewBuilder,
        look: PageLook,
        ears: PageEars,
    ) -> Result<Self, String> {
        let holder = HostView::of(parent)
            .and_then(PageHolder::inside)
            .ok_or("the window has no view for a page")?;
        let view = builder
            .with_visible(false)
            .with_focused(false)
            .build_as_child(&holder)
            .map_err(|error| error.to_string())?;
        let web = view.webview();
        holder.fill_with(&web);
        let drawn = ears.drawn;
        let watch = LoadWatch::on(&web, move |_| drawn());
        let page = Self {
            view,
            holder,
            curtain: Cell::default(),
            _watch: watch,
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
