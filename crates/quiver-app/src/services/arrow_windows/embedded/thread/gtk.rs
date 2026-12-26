use std::cell::RefCell;

use super::PageThread;
use crate::services::arrow_windows::embedded::page_job::PageJob;
use crate::services::arrow_windows::embedded::pages::Pages;
use crate::services::gtk_thread;

thread_local! {
    static PAGES: RefCell<Pages> = RefCell::new(Pages::default());
}

pub(in super::super) struct GtkThread;

impl GtkThread {
    pub fn start() -> Result<Self, String> {
        gtk_thread::ensure()?;
        Ok(Self)
    }
}

impl PageThread for GtkThread {
    fn post(
        &self,
        job: PageJob,
    ) {
        let posted = gtk_thread::post(Box::new(move || {
            PAGES.with(|pages| pages.borrow_mut().run(job));
        }));
        if let Err(error) = posted {
            log::error!("the GTK thread is gone: {error}");
        }
    }
}
