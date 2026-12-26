mod asks;
mod files_thread;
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
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use gpui::{App, Window};
use quiver_platform::downloads::DownloadPlaces;
use quiver_platform::{DialogWords, PageSpeaker};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};
#[cfg(target_os = "linux")]
use tokio::sync::oneshot;

use super::{PageArgs, PageChannels, PageLauncher};
use crate::services::{Error, Result};
use asks::{Asks, PageAsk};
use files_thread::FilesThread;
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
    files: OnceLock<std::result::Result<FilesThread, String>>,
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
            files: OnceLock::new(),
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
        self.thread.get()?.as_ref().ok()?;
        let (done, waited) = oneshot::channel();
        self.post_if_started(PageJob::Settle(done));
        Some(Box::pin(async move {
            waited.await.ok();
        }))
    }

    #[cfg(not(target_os = "linux"))]
    pub fn all_gone(&self) -> Option<PagesGone> {
        None
    }

    pub fn all_gone_and_their_files_done(&self) -> Option<PagesGone> {
        let files = self.files.get()?.as_ref().ok()?.clone();
        let gone = self.all_gone();
        Some(Box::pin(async move {
            if let Some(gone) = gone {
                gone.await;
            }
            files.has_done_what_was_posted().await;
        }))
    }

    #[cfg(target_os = "linux")]
    pub fn end_all(&self) {
        self.post_if_started(PageJob::EndAll);
    }

    #[cfg(not(target_os = "linux"))]
    pub fn end_all(&self) {
        UiThread::run_now(PageJob::EndAll);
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

    fn files_thread(&self) -> Result<FilesThread> {
        let started = self
            .files
            .get_or_init(|| FilesThread::start().map_err(|error| error.to_string()));
        started.clone().map_err(Error::Page)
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
            files: self.files_thread()?,
            asks: self.asks.clone(),
            thread: self.page_thread()?,
        };
        Ok(launch::launch(work, from_page, end_of(patience())))
    }
}

#[cfg(test)]
impl EmbeddedPages {
    pub(crate) fn with_files_done_by_hand(
    ) -> (Self, std::sync::mpsc::Receiver<files_thread::FileJob>) {
        let (files, inbox) = FilesThread::done_by_hand();
        let pages = Self {
            files: OnceLock::from(Ok(files)),
            ..Self::new()
        };
        (pages, inbox)
    }
}

#[cfg(test)]
#[cfg(target_os = "linux")]
mod tests {
    use std::sync::mpsc;

    use super::*;

    #[tokio::test]
    async fn the_pages_are_waited_for_until_their_files_are_done() {
        let pages = EmbeddedPages::new();
        assert!(pages.all_gone_and_their_files_done().is_none());
        pages.page_thread().unwrap();
        let (go_on, waiting) = oneshot::channel::<()>();
        let (said, heard) = mpsc::channel();
        let files = said.clone();
        let job = move || {
            waiting.blocking_recv().unwrap();
            files.send("files").unwrap();
        };
        pages.files_thread().unwrap().post(job).unwrap();
        pages.end_all();
        let done = pages.all_gone_and_their_files_done().unwrap();
        tokio::join!(
            async {
                done.await;
                said.send("done").unwrap();
            },
            async { go_on.send(()).unwrap() },
        );
        assert_eq!(heard.try_iter().collect::<Vec<_>>(), ["files", "done"]);
    }
}
