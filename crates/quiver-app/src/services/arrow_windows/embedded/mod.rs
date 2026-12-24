mod asks;
mod launch;
mod native;
mod open_page;
mod page;
mod page_guard;
mod page_job;
mod pages;
mod parent;
mod patience;
#[cfg(target_os = "linux")]
mod photograph;
mod thread;

use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(target_os = "linux")]
use std::sync::OnceLock;
use std::sync::{Arc, Mutex, PoisonError};
#[cfg(target_os = "linux")]
use std::time::Duration;

use gpui::{App, Window};
use quiver_platform::{DialogWords, PageSpeaker};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

use super::{HelperArgs, HelperLauncher, HelperLink};
#[cfg(target_os = "linux")]
use crate::services::Error;
use crate::services::Result;
use asks::{Asks, PageAsk};
pub use page::look::PageLook;
pub use page::PageHome;
use page::PageWork;
use page_job::PageJob;
pub(crate) use parent::Arrival;
pub use parent::ParentHandle;
use patience::{end_of, patience};
#[cfg(target_os = "linux")]
use thread::GtkThread;
use thread::PageThread;
#[cfg(not(target_os = "linux"))]
use thread::UiThread;

#[cfg(target_os = "linux")]
const LAST_WAIT: Duration = Duration::from_secs(1);

pub(crate) type ParentSlot = Arc<Mutex<Option<ParentHandle>>>;

pub struct EmbeddedPages {
    parent: ParentSlot,
    next_id: AtomicU64,
    asks: Asks,
    words: Mutex<DialogWords>,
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
            parent: Arc::default(),
            next_id: AtomicU64::new(1),
            asks,
            words: Mutex::default(),
            asked: Mutex::new(Some(asked)),
            #[cfg(target_os = "linux")]
            look: Mutex::default(),
            #[cfg(target_os = "linux")]
            thread: OnceLock::new(),
            #[cfg(not(target_os = "linux"))]
            thread: Arc::new(UiThread::new()),
        }
    }

    pub fn attach(
        &self,
        window: &Window,
    ) {
        let handle = ParentHandle::of(window);
        if handle.is_none() {
            log::error!("the main window has no native handle: arrow apps cannot be shown");
        }
        *self.parent.lock().unwrap_or_else(PoisonError::into_inner) = handle;
    }

    pub fn start(
        &self,
        cx: &mut App,
    ) {
        #[cfg(not(target_os = "linux"))]
        self.thread.pump(self.parent.clone(), cx);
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
        let (handle, scale) = (window.window_handle(), window.scale_factor());
        let main = self.parent.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(main) = main.as_ref().filter(|main| main.window() == handle) {
            main.rescale(scale);
        }
        drop(main);
        self.post_if_started(PageJob::Rescale(handle, scale));
    }

    #[cfg(target_os = "macos")]
    pub async fn dialogs_ended(&self) {
        let (done, waited) = tokio::sync::oneshot::channel();
        self.post_if_started(PageJob::EndDialogs(done));
        waited.await.ok();
    }

    #[cfg(not(target_os = "macos"))]
    pub async fn dialogs_ended(&self) {}

    #[cfg(target_os = "linux")]
    pub async fn settled(&self) {
        let (done, waited) = tokio::sync::oneshot::channel();
        self.post_if_started(PageJob::Settle(done));
        tokio::time::timeout(LAST_WAIT, waited).await.ok();
    }

    #[cfg(not(target_os = "linux"))]
    pub async fn settled(&self) {}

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
            let thread = GtkThread::start(self.parent.clone())?;
            let look = *self.look.lock().unwrap_or_else(PoisonError::into_inner);
            thread.post(PageJob::Wear(look));
            Ok(Arc::new(thread))
        });
        match started {
            Ok(thread) => Ok(thread.clone()),
            Err(error) => Err(Error::Helper(error.clone())),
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

impl HelperLauncher for EmbeddedPages {
    fn launch(
        &self,
        args: &HelperArgs,
    ) -> Result<HelperLink> {
        let (events, from_helper) = unbounded_channel();
        let work = PageWork {
            id: self.next_id.fetch_add(1, Ordering::Relaxed),
            url: args.url.clone(),
            home: args.home.clone(),
            speaker: PageSpeaker {
                name: args.title.clone(),
                words: self
                    .words
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .clone(),
            },
            events,
            asks: self.asks.clone(),
            thread: self.page_thread()?,
        };
        Ok(launch::launch(work, from_helper, end_of(patience())))
    }
}
