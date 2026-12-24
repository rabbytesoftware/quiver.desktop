use std::cell::RefCell;
use std::sync::Mutex;

use gpui::App;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

use super::PageThread;
use crate::services::arrow_windows::embedded::page_job::PageJob;
use crate::services::arrow_windows::embedded::pages::Pages;
use crate::services::arrow_windows::embedded::ParentSlot;

thread_local! {
    static PAGES: RefCell<Pages> = RefCell::new(Pages::default());
}

pub(in super::super) struct UiThread {
    jobs: UnboundedSender<PageJob>,
    inbox: Mutex<Option<UnboundedReceiver<PageJob>>>,
}

impl UiThread {
    pub fn new() -> Self {
        let (jobs, inbox) = unbounded_channel();
        Self {
            jobs,
            inbox: Mutex::new(Some(inbox)),
        }
    }

    pub fn pump(
        &self,
        parent: ParentSlot,
        cx: &App,
    ) {
        let Some(mut inbox) = self.inbox.lock().ok().and_then(|mut inbox| inbox.take()) else {
            return;
        };
        cx.spawn(async move |_| {
            while let Some(job) = inbox.recv().await {
                let parent = parent.lock().ok().and_then(|slot| slot.clone());
                PAGES.with(|pages| pages.borrow_mut().run(job, parent.as_ref()));
            }
        })
        .detach();
    }
}

impl PageThread for UiThread {
    fn post(
        &self,
        job: PageJob,
    ) {
        self.jobs.send(job).ok();
    }
}
