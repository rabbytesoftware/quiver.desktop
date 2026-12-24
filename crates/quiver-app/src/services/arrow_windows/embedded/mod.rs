mod asks;
#[cfg(any(test, not(target_os = "macos")))]
mod chords;
#[cfg(any(test, target_os = "macos"))]
mod curtain;
mod frame;
mod look;
mod native;
mod page;
mod page_reply;
mod pages;
mod parent;
#[cfg(target_os = "linux")]
mod photograph;
#[cfg(target_os = "linux")]
mod thread_gtk;
#[cfg(not(target_os = "linux"))]
mod thread_ui;
#[cfg(target_os = "linux")]
mod x11_lookup;

use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(target_os = "linux")]
use std::sync::OnceLock;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use gpui::{App, Window};
use quiver_arrow_host::{HostToWindow, WindowToHost};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::task::JoinHandle;

use super::launcher::{HelperArgs, HelperLauncher, HelperLink};
#[cfg(target_os = "linux")]
use crate::services::Error;
use crate::services::Result;
use asks::{Asks, PageAsk};
pub use look::PageLook;
pub use page::PageHome;
use page::PageWork;
use pages::Pages;
pub(crate) use parent::Arrival;
pub use parent::ParentHandle;

const PATIENCE: Duration = Duration::from_secs(3);
#[cfg(target_os = "linux")]
const LAST_WAIT: Duration = Duration::from_secs(1);

pub(crate) type ParentSlot = Arc<Mutex<Option<ParentHandle>>>;
pub(crate) type Job = Box<dyn FnOnce(&mut Pages, Option<&ParentHandle>) + Send>;

pub(crate) trait PageThread: Send + Sync {
    fn post(
        &self,
        job: Job,
    );
}

pub struct EmbeddedPages {
    parent: ParentSlot,
    next_id: AtomicU64,
    asks: Asks,
    asked: Mutex<Option<UnboundedReceiver<PageAsk>>>,
    #[cfg(target_os = "linux")]
    look: Mutex<PageLook>,
    #[cfg(target_os = "linux")]
    thread: OnceLock<std::result::Result<Arc<thread_gtk::GtkThread>, String>>,
    #[cfg(not(target_os = "linux"))]
    thread: Arc<thread_ui::UiThread>,
}

impl EmbeddedPages {
    pub fn new() -> Self {
        let (asks, asked) = unbounded_channel();
        Self {
            parent: Arc::default(),
            next_id: AtomicU64::new(1),
            asks,
            asked: Mutex::new(Some(asked)),
            #[cfg(target_os = "linux")]
            look: Mutex::default(),
            #[cfg(target_os = "linux")]
            thread: OnceLock::new(),
            #[cfg(not(target_os = "linux"))]
            thread: Arc::new(thread_ui::UiThread::new()),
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

    pub fn wear(
        &self,
        look: PageLook,
    ) {
        #[cfg(target_os = "linux")]
        {
            *self.look.lock().unwrap_or_else(PoisonError::into_inner) = look;
        }
        self.post_if_started(Box::new(move |pages, _| pages.wear(look)));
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
        self.post_if_started(Box::new(move |pages, _| pages.rescale(handle, scale)));
    }

    #[cfg(target_os = "linux")]
    pub async fn settled(&self) {
        let (done, waited) = tokio::sync::oneshot::channel();
        self.post_if_started(Box::new(move |_, _| {
            done.send(()).ok();
        }));
        tokio::time::timeout(LAST_WAIT, waited).await.ok();
    }

    #[cfg(not(target_os = "linux"))]
    pub async fn settled(&self) {}

    #[cfg(target_os = "linux")]
    fn post_if_started(
        &self,
        job: Job,
    ) {
        if let Some(Ok(thread)) = self.thread.get() {
            thread.post(job);
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn post_if_started(
        &self,
        job: Job,
    ) {
        self.thread.post(job);
    }

    #[cfg(target_os = "linux")]
    fn page_thread(&self) -> Result<Arc<dyn PageThread>> {
        let started = self.thread.get_or_init(|| {
            let thread = thread_gtk::GtkThread::start(self.parent.clone())?;
            let look = *self.look.lock().unwrap_or_else(PoisonError::into_inner);
            thread.post(Box::new(move |pages, _| pages.wear(look)));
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

struct PageGuard {
    thread: Arc<dyn PageThread>,
    id: u64,
    tasks: [JoinHandle<()>; 2],
}

impl Drop for PageGuard {
    fn drop(&mut self) {
        for task in &self.tasks {
            task.abort();
        }
        let id = self.id;
        self.thread
            .post(Box::new(move |pages, _| pages.destroy(id)));
    }
}

impl HelperLauncher for EmbeddedPages {
    fn launch(
        &self,
        args: &HelperArgs,
    ) -> Result<HelperLink> {
        let thread = self.page_thread()?;
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (to_helper, commands) = unbounded_channel();
        let (events, from_helper) = unbounded_channel();
        let work = PageWork {
            url: args.url.clone(),
            home: args.home.clone(),
            events: events.clone(),
            asks: self.asks.clone(),
            drawn: drawer(&thread, id),
            load: loader(&thread, id),
        };
        let drawn = work.drawn.clone();
        thread.post(Box::new(move |pages, main| create(pages, id, work, main)));
        let patience = tokio::spawn(async move {
            tokio::time::sleep(PATIENCE).await;
            drawn();
        });
        let relay = tokio::spawn(relay((thread.clone(), id), commands, events));
        Ok(HelperLink {
            to_helper,
            from_helper,
            guard: Box::new(PageGuard {
                thread,
                id,
                tasks: [patience, relay],
            }),
        })
    }
}

fn drawer(
    thread: &Arc<dyn PageThread>,
    id: u64,
) -> Arc<dyn Fn() + Send + Sync> {
    let thread = thread.clone();
    Arc::new(move || thread.post(Box::new(move |pages, _| pages.draw(id))))
}

fn loader(
    thread: &Arc<dyn PageThread>,
    id: u64,
) -> Arc<dyn Fn(String) + Send + Sync> {
    let thread = thread.clone();
    Arc::new(move |url| thread.post(Box::new(move |pages, _| pages.load(id, &url))))
}

fn create(
    pages: &mut Pages,
    id: u64,
    work: PageWork,
    main: Option<&ParentHandle>,
) {
    let events = work.events.clone();
    let outcome = match pages.create(id, work, main) {
        Ok(()) => WindowToHost::Ready,
        Err(error) => {
            log::error!("could not open the arrow app's page: {error}");
            WindowToHost::Closed
        }
    };
    events.send(outcome).ok();
}

async fn relay(
    (thread, id): (Arc<dyn PageThread>, u64),
    mut commands: UnboundedReceiver<HostToWindow>,
    events: UnboundedSender<WindowToHost>,
) {
    while let Some(command) = commands.recv().await {
        if command == HostToWindow::Close {
            thread.post(Box::new(move |pages, _| {
                pages.destroy(id);
                events.send(WindowToHost::Closed).ok();
            }));
            return;
        }
        thread.post(Box::new(move |pages, _| pages.apply(id, command)));
    }
}
