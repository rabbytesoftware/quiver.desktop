#[cfg(any(test, not(target_os = "macos")))]
pub(super) mod chords;
#[cfg(any(test, target_os = "macos"))]
pub(super) mod curtain;
pub(super) mod frame;
mod gate;
mod home;
pub(super) mod look;
mod pace;
mod page_downloads;
mod reply;
mod started_download;
mod waiting;
mod work;

use std::time::Instant;

use quiver_arrow_host::{PageBounds, ProtocolResponse, SCHEME};
use wry::{NewWindowResponse, WebViewBuilder};

pub(super) use gate::PageGate;
pub use home::PageHome;
pub(super) use work::PageWork;

use super::native::NativePage;
use super::parent::ParentHandle;
use frame::PageFrame;
use look::PageLook;
use page_downloads::{has_ended, PageDownloads};
use reply::PageReply;
use waiting::Waiting;

pub(super) struct Page {
    native: NativePage,
    parent: ParentHandle,
    waiting: Waiting,
    bounds: Option<PageBounds>,
}

impl Page {
    pub fn open(
        work: PageWork,
        parent: &ParentHandle,
        look: PageLook,
    ) -> Result<Self, String> {
        let waiting = Waiting::default();
        let url = work.url.clone();
        let downloads = PageDownloads::of(&url, work.places.clone());
        let gate = PageGate::of(work, waiting.clone());
        let builder = saving(guarded(WebViewBuilder::new(), &gate), downloads).with_url(&url);
        Ok(Self {
            native: NativePage::open(parent, builder, look, gate)?,
            parent: parent.clone(),
            waiting,
            bounds: None,
        })
    }

    pub fn native(&self) -> &NativePage {
        &self.native
    }

    pub fn parent(&self) -> &ParentHandle {
        &self.parent
    }

    pub fn place(
        &mut self,
        bounds: PageBounds,
    ) {
        self.bounds = Some(bounds);
        self.place_again();
    }

    pub fn place_again(&self) {
        let Some(bounds) = self.bounds else {
            return;
        };
        let scale = self.parent.scale();
        self.native
            .place(PageFrame::on_whole_pixels(bounds, scale), scale);
    }

    pub fn answer(
        &self,
        response: ProtocolResponse,
    ) {
        if let Some(reply) = self.waiting.take(response.id) {
            reply.send(response);
        }
    }

    pub fn run(
        &self,
        script: &str,
    ) {
        if let Err(error) = self.native.web().evaluate_script(script) {
            log::warn!("an arrow's page did not run a script: {error}");
        }
    }

    pub fn load(
        &self,
        url: &str,
    ) {
        if let Err(error) = self.native.web().load_url(url) {
            log::warn!("an arrow's page did not load an address: {error}");
        }
    }
}

fn guarded<'a>(
    builder: WebViewBuilder<'a>,
    gate: &PageGate,
) -> WebViewBuilder<'a> {
    let (server, windows) = (gate.clone(), gate.clone());
    builder
        .with_asynchronous_custom_protocol(SCHEME.to_owned(), move |_, request, responder| {
            server.serves(request, PageReply::to(responder));
        })
        .with_new_window_req_handler(move |link, _| {
            windows.opens(link, Instant::now());
            NewWindowResponse::Deny
        })
}

fn saving(
    builder: WebViewBuilder<'_>,
    downloads: PageDownloads,
) -> WebViewBuilder<'_> {
    let ended = downloads.clone();
    builder
        .with_download_started_handler(move |from, to| {
            let place = downloads.place(from, to, Instant::now());
            let is_allowed = place.is_some();
            *to = place.unwrap_or_default();
            is_allowed
        })
        .with_download_completed_handler(move |from, _, _| has_ended(ended.saved(&from)))
}
