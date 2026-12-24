use std::cell::RefCell;

use super::PageThread;
use crate::services::arrow_windows::embedded::page_job::PageJob;
use crate::services::arrow_windows::embedded::pages::Pages;
use crate::services::arrow_windows::embedded::ParentSlot;
use crate::services::gtk_thread;

thread_local! {
    static PAGES: RefCell<Pages> = RefCell::new(Pages::default());
}

pub(in super::super) fn with_pages(act: impl FnOnce(&mut Pages)) {
    PAGES.with(|pages| {
        if let Ok(mut pages) = pages.try_borrow_mut() {
            act(&mut pages);
        }
    });
}

pub(in super::super) struct GtkThread {
    parent: ParentSlot,
}

impl GtkThread {
    pub fn start(parent: ParentSlot) -> Result<Self, String> {
        gtk_thread::ensure()?;
        Ok(Self { parent })
    }
}

impl PageThread for GtkThread {
    fn post(
        &self,
        job: PageJob,
    ) {
        let parent = self.parent.clone();
        let posted = gtk_thread::post(Box::new(move || {
            let parent = parent.lock().ok().and_then(|slot| slot.clone());
            PAGES.with(|pages| pages.borrow_mut().run(job, parent.as_ref()));
        }));
        if let Err(error) = posted {
            log::error!("the GTK thread is gone: {error}");
        }
    }
}
