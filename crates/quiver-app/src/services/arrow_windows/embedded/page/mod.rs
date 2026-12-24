mod choice;
#[cfg(any(test, not(target_os = "macos")))]
pub(super) mod chords;
#[cfg(any(test, target_os = "macos"))]
pub(super) mod curtain;
mod downloads;
pub(super) mod frame;
mod gate;
mod hearing;
pub(super) mod look;
mod pace;
mod reply;
mod waiting;
mod work;

#[cfg(any(test, not(target_os = "macos")))]
use std::path::PathBuf;
use std::time::Instant;

use quiver_arrow_host::{PageBounds, ProtocolResponse, SCHEME};
use wry::{NewWindowResponse, WebViewAttributes, WebViewBuilder};

pub(super) use choice::Choice;
pub(super) use downloads::{DownloadDesk, EndedDownload, PageDownloads, SuggestedName};
pub(super) use gate::PageGate;
pub(super) use work::PageWork;

use super::native::NativePage;
use super::parent::ParentHandle;
use downloads::CutOff;
use frame::PageFrame;
use look::PageLook;
use reply::PageReply;
use waiting::Waiting;

pub(super) struct Page {
    native: NativePage,
    downloads: CutOff,
    parent: ParentHandle,
    waiting: Waiting,
    bounds: Option<PageBounds>,
}

impl Page {
    pub fn open(
        work: PageWork,
        look: PageLook,
    ) -> Result<Self, String> {
        let waiting = Waiting::default();
        let (url, parent) = (work.url.clone(), work.parent.clone());
        let downloads = PageDownloads::of(&work);
        let desk = DownloadDesk::of(&work, downloads);
        let gate = PageGate::of(work, waiting.clone());
        let builder = guarded(WebViewBuilder::new_with_attributes(saving_nothing()), &gate);
        #[cfg(target_os = "macos")]
        let builder = saving(builder, &downloads);
        let native = NativePage::open(&parent, builder.with_url(&url), look, gate)?;
        #[cfg(not(target_os = "macos"))]
        native.hear_downloads(&desk)?;
        Ok(Self {
            native,
            downloads: CutOff(desk),
            parent,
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

#[cfg(any(test, not(target_os = "macos")))]
impl Page {
    pub fn save_to(
        &self,
        download: u64,
        written: Option<PathBuf>,
    ) {
        self.downloads.0.answer(download, written);
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        self.downloads.0.close();
    }
}

fn saving_nothing() -> WebViewAttributes<'static> {
    WebViewAttributes {
        download_started_handler: None,
        ..WebViewAttributes::default()
    }
}

fn guarded<'a>(
    builder: WebViewBuilder<'a>,
    gate: &PageGate,
) -> WebViewBuilder<'a> {
    let (server, windows) = (gate.clone(), gate.clone());
    #[cfg(not(target_os = "linux"))]
    let navigation = gate.clone();
    #[cfg(not(target_os = "linux"))]
    let builder = builder.with_navigation_handler(move |link| {
        let choice = navigation.choice(&link);
        navigation.acts_on(choice, link, Instant::now());
        choice == Choice::Stay
    });
    builder
        .with_asynchronous_custom_protocol(SCHEME.to_owned(), move |_, request, responder| {
            server.serves(request, PageReply::to(responder));
        })
        .with_new_window_req_handler(move |link, _| {
            windows.opens(link, Instant::now());
            NewWindowResponse::Deny
        })
}

#[cfg(target_os = "macos")]
fn saving<'a>(
    builder: WebViewBuilder<'a>,
    downloads: &PageDownloads,
) -> WebViewBuilder<'a> {
    let builder = telling_ends(builder, downloads.clone());
    let downloads = downloads.clone();
    builder.with_download_started_handler(move |from, to| {
        let suggested = SuggestedName::FreeInItsFolder(to.clone());
        let written = downloads.begin(from, &suggested, Instant::now());
        let is_allowed = written.is_some();
        *to = written.unwrap_or_default();
        is_allowed
    })
}

#[cfg(target_os = "macos")]
fn telling_ends(
    builder: WebViewBuilder<'_>,
    downloads: PageDownloads,
) -> WebViewBuilder<'_> {
    builder.with_download_completed_handler(move |from, written, is_whole| {
        downloads.has_ended(&EndedDownload {
            from,
            written,
            is_whole,
        });
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wry_itself_saves_nothing() {
        assert!(saving_nothing().download_started_handler.is_none());
    }
}
