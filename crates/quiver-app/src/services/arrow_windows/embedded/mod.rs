mod asks;
mod launch;
mod native;
mod page;
mod page_guard;
mod page_job;
mod pages;
mod parent;
mod patience;
mod thread;

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(target_os = "linux")]
use std::sync::OnceLock;
use std::sync::{Arc, Mutex, PoisonError};

use gpui::{App, Window};
use quiver_platform::downloads::DownloadPlaces;
use quiver_platform::{DialogWords, PageSpeaker};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

use super::{PageArgs, PageChannels, PageLauncher};
#[cfg(target_os = "linux")]
use crate::services::Error;
use crate::services::Result;
use asks::{Asks, PageAsk};
pub use page::look::PageLook;
use page::PageWork;
use page_job::PageJob;
pub use parent::ParentHandle;
use patience::{end_of, patience};
#[cfg(target_os = "linux")]
use thread::GtkThread;
use thread::PageThread;
#[cfg(not(target_os = "linux"))]
use thread::UiThread;

pub type PagesGone = Pin<Box<dyn Future<Output = ()>>>;
pub(crate) type Places = Arc<Mutex<Option<DownloadPlaces>>>;

pub struct EmbeddedPages {
    next_id: AtomicU64,
    asks: Asks,
    words: Mutex<DialogWords>,
    places: Places,
    asked: Mutex<Option<UnboundedReceiver<PageAsk>>>,
    #[cfg(target_os = "linux")]
    look: Mutex<PageLook>,
    #[cfg(target_os = "linux")]
    thread: OnceLock<std::result::Result<Arc<GtkThread>, String>>,
    #[cfg(not(target_os = "linux"))]
    thread: Arc<UiThread>,
}

impl EmbeddedPages {
    pub fn new() -> Self {
        let (asks, asked) = unbounded_channel();
        Self {
            next_id: AtomicU64::new(1),
            asks,
            words: Mutex::default(),
            places: Arc::new(Mutex::new(DownloadPlaces::of_this_person())),
            asked: Mutex::new(Some(asked)),
            #[cfg(target_os = "linux")]
            look: Mutex::default(),
            #[cfg(target_os = "linux")]
            thread: OnceLock::new(),
            #[cfg(not(target_os = "linux"))]
            thread: Arc::new(UiThread::new()),
        }
    }

    pub fn start(
        &self,
        cx: &mut App,
    ) {
        #[cfg(not(target_os = "linux"))]
        self.thread.pump(cx);
        let asked = self
            .asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(asked) = asked {
            asks::answer(asked, cx);
        }
    }

    pub fn word_dialogs(
        &self,
        words: DialogWords,
    ) {
        *self.words.lock().unwrap_or_else(PoisonError::into_inner) = words;
    }

    pub fn wear(
        &self,
        look: PageLook,
    ) {
        #[cfg(target_os = "linux")]
        {
            *self.look.lock().unwrap_or_else(PoisonError::into_inner) = look;
        }
        self.post_if_started(PageJob::Wear(look));
    }

    pub fn rescaled(
        &self,
        window: &Window,
    ) {
        self.post_if_started(PageJob::Rescale(
            window.window_handle(),
            window.scale_factor(),
        ));
    }

    #[cfg(target_os = "linux")]
    pub fn all_gone(&self) -> Option<PagesGone> {
        let thread = self.thread.get()?.as_ref().ok()?;
        let (done, waited) = tokio::sync::oneshot::channel();
        thread.post(PageJob::Settle(done));
        Some(Box::pin(async move {
            waited.await.ok();
        }))
    }

    #[cfg(not(target_os = "linux"))]
    pub fn all_gone(&self) -> Option<PagesGone> {
        None
    }

    #[cfg(target_os = "linux")]
    fn post_if_started(
        &self,
        job: PageJob,
    ) {
        if let Some(Ok(thread)) = self.thread.get() {
            thread.post(job);
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn post_if_started(
        &self,
        job: PageJob,
    ) {
        self.thread.post(job);
    }

    #[cfg(target_os = "linux")]
    fn page_thread(&self) -> Result<Arc<dyn PageThread>> {
        let started = self.thread.get_or_init(|| {
            let thread = GtkThread::start()?;
            let look = *self.look.lock().unwrap_or_else(PoisonError::into_inner);
            thread.post(PageJob::Wear(look));
            Ok(Arc::new(thread))
        });
        match started {
            Ok(thread) => Ok(thread.clone()),
            Err(error) => Err(Error::Page(error.clone())),
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn page_thread(&self) -> Result<Arc<dyn PageThread>> {
        Ok(self.thread.clone())
    }
}

impl Default for EmbeddedPages {
    fn default() -> Self {
        Self::new()
    }
}

impl PageLauncher for EmbeddedPages {
    fn launch(
        &self,
        args: &PageArgs,
    ) -> Result<PageChannels> {
        let (events, from_page) = unbounded_channel();
        let work = PageWork {
            id: self.next_id.fetch_add(1, Ordering::Relaxed),
            url: args.url.clone(),
            parent: args.parent.clone(),
            speaker: PageSpeaker {
                name: args.title.clone(),
                words: self
                    .words
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .clone(),
            },
            events,
            places: self.places.clone(),
            asks: self.asks.clone(),
            thread: self.page_thread()?,
        };
        Ok(launch::launch(work, from_page, end_of(patience())))
    }
}
