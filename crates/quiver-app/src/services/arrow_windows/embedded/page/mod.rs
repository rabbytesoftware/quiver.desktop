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

use std::path::PathBuf;
use std::time::Instant;

use quiver_arrow_host::{PageBounds, ProtocolResponse, SCHEME};
use wry::{NewWindowResponse, WebViewAttributes, WebViewBuilder};

pub(super) use choice::Choice;
pub(super) use downloads::{DownloadDesk, EndedDownload, SuggestedName};
pub(super) use gate::PageGate;
pub(super) use work::PageWork;

use super::native::NativePage;
use super::parent::ParentHandle;
use downloads::CutOff;
use frame::PageFrame;
use look::PageLook;
use reply::PageReply;
use waiting::Waiting;

type SaveHandler = Box<dyn FnMut(String, &mut PathBuf) -> bool>;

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
        let desk = DownloadDesk::of(&work);
        let gate = PageGate::of(work, waiting.clone());
        let builder = guarded(WebViewBuilder::new_with_attributes(saving_nothing()), &gate);
        let native = NativePage::open(&parent, builder.with_url(&url), look, gate)?;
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

    #[cfg(windows)]
    pub fn answer_dialog(
        &self,
        given: Option<String>,
    ) {
        self.native.answer_dialog(given);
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
        download_started_handler: refusal(),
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
fn refusal() -> Option<SaveHandler> {
    Some(Box::new(|_, _| false))
}

#[cfg(not(target_os = "macos"))]
fn refusal() -> Option<SaveHandler> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wry_itself_saves_nothing() {
        let handler = saving_nothing().download_started_handler;
        let saves = handler.map(|mut saves| saves(String::new(), &mut PathBuf::new()));
        assert_ne!(saves, Some(true));
    }
}
