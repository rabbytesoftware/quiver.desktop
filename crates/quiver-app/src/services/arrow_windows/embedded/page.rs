use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use quiver_arrow_host::{PageBounds, ProtocolRequest, ProtocolResponse, WindowToHost, SCHEME};
use quiver_platform::links::{LinkRule, LinkTarget};
use tokio::sync::mpsc::UnboundedSender;
use wry::http::Request;
use wry::{NewWindowResponse, WebViewBuilder};

use super::asks::{Asks, PageAsk};
use super::frame::PageFrame;
use super::look::PageLook;
use super::native::{NativePage, PageEars};
use super::page_reply::PageReply;
use super::parent::ParentHandle;

#[derive(Clone, Default)]
struct Waiting(Arc<Mutex<HashMap<u64, PageReply>>>);

impl Waiting {
    fn keep(
        &self,
        id: u64,
        reply: PageReply,
    ) {
        self.map().insert(id, reply);
    }

    fn take(
        &self,
        id: u64,
    ) -> Option<PageReply> {
        self.map().remove(&id)
    }

    fn map(&self) -> std::sync::MutexGuard<'_, HashMap<u64, PageReply>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Clone)]
pub(super) struct PageWork {
    pub url: String,
    pub home: PageHome,
    pub events: UnboundedSender<WindowToHost>,
    pub asks: Asks,
    pub drawn: Arc<dyn Fn() + Send + Sync>,
    pub load: Arc<dyn Fn(String) + Send + Sync>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageHome {
    MainWindow,
    Own(ParentHandle),
}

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
        let builder = serve(WebViewBuilder::new(), &work, waiting.clone());
        let builder = guard_links(builder, &work).with_url(&work.url);
        let drawn = work.drawn.clone();
        let ears = PageEars {
            drawn: Box::new(move || drawn()),
            chord: chords_of(&work),
        };
        let native = NativePage::open(parent, builder, look, ears)?;
        Ok(Self {
            native,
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

fn chords_of(work: &PageWork) -> Option<Arc<dyn Fn(&'static str)>> {
    let PageHome::Own(parent) = &work.home else {
        return None;
    };
    let (asks, window) = (work.asks.clone(), parent.window());
    Some(Arc::new(move |chord| {
        asks.send(PageAsk::Press(window, chord)).ok();
    }))
}

fn serve<'a>(
    builder: WebViewBuilder<'a>,
    work: &PageWork,
    waiting: Waiting,
) -> WebViewBuilder<'a> {
    let (requests, shim) = (work.events.clone(), work.events.clone());
    let next = AtomicU64::new(1);
    let own = LinkRule::of_page(&work.url);
    builder
        .with_asynchronous_custom_protocol(SCHEME.to_owned(), move |_, request, responder| {
            let id = next.fetch_add(1, Ordering::Relaxed);
            waiting.keep(id, PageReply::to(responder));
            let asked = WindowToHost::ProtocolRequest(request_of(id, request));
            if requests.send(asked).is_err() {
                drop(waiting.take(id));
            }
        })
        .with_ipc_handler(move |request| {
            if own.decide(&request.uri().to_string()) != LinkTarget::Page {
                return;
            }
            let json = request.body().clone();
            shim.send(WindowToHost::Shim { json }).ok();
        })
}

fn request_of(
    id: u64,
    request: Request<Vec<u8>>,
) -> ProtocolRequest {
    let headers = request
        .headers()
        .iter()
        .filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.to_owned())))
        .collect();
    ProtocolRequest {
        id,
        method: request.method().to_string(),
        uri: request.uri().to_string(),
        headers,
        body: request.into_body(),
    }
}

fn guard_links<'a>(
    builder: WebViewBuilder<'a>,
    work: &PageWork,
) -> WebViewBuilder<'a> {
    let rule = LinkRule::of_page(&work.url);
    let (asks, new_window_rule) = (work.asks.clone(), rule.clone());
    let (new_window_asks, load) = (work.asks.clone(), work.load.clone());
    builder
        .with_navigation_handler(move |link| stays(rule.decide(&link), link, &asks))
        .with_new_window_req_handler(move |link, _| {
            let target = new_window_rule.decide(&link);
            if target == LinkTarget::Page {
                load(link);
                return NewWindowResponse::Deny;
            }
            stays(target, link, &new_window_asks);
            NewWindowResponse::Deny
        })
}

fn stays(
    target: LinkTarget,
    link: String,
    asks: &Asks,
) -> bool {
    match target {
        LinkTarget::Page | LinkTarget::Frame => true,
        LinkTarget::SystemBrowser => {
            asks.send(PageAsk::OpenLink(link)).ok();
            false
        }
        LinkTarget::Refuse => {
            log::warn!("an arrow's page asked for an address Quiver does not open");
            false
        }
    }
}
