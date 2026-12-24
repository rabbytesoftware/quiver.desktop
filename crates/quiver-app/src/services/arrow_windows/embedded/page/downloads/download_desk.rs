#[cfg(any(test, not(target_os = "macos")))]
use std::cell::RefCell;
#[cfg(any(test, not(target_os = "macos")))]
use std::path::PathBuf;
#[cfg(any(test, not(target_os = "macos")))]
use std::rc::Rc;
#[cfg(any(test, not(target_os = "macos")))]
use std::sync::Arc;
#[cfg(any(test, not(target_os = "macos")))]
use std::time::Instant;

#[cfg(any(test, not(target_os = "macos")))]
use super::ended_download::EndedDownload;
use super::page_downloads::PageDownloads;
#[cfg(any(test, not(target_os = "macos")))]
use super::suggested_name::SuggestedName;
#[cfg(any(test, not(target_os = "macos")))]
use super::unanswered::Unanswered;
use crate::services::arrow_windows::embedded::files_thread::FilesThread;
use crate::services::arrow_windows::embedded::page::PageWork;
#[cfg(any(test, not(target_os = "macos")))]
use crate::services::arrow_windows::embedded::page_job::PageJob;
#[cfg(any(test, not(target_os = "macos")))]
use crate::services::arrow_windows::embedded::thread::PageThread;

#[derive(Clone)]
pub(in crate::services::arrow_windows::embedded) struct DownloadDesk {
    downloads: PageDownloads,
    files: FilesThread,
    #[cfg(any(test, not(target_os = "macos")))]
    page: u64,
    #[cfg(any(test, not(target_os = "macos")))]
    thread: Arc<dyn PageThread>,
    #[cfg(any(test, not(target_os = "macos")))]
    unanswered: Rc<RefCell<Unanswered>>,
}

impl DownloadDesk {
    pub(in super::super) fn of(
        work: &PageWork,
        downloads: PageDownloads,
    ) -> Self {
        Self {
            downloads,
            files: work.files.clone(),
            #[cfg(any(test, not(target_os = "macos")))]
            page: work.id,
            #[cfg(any(test, not(target_os = "macos")))]
            thread: work.thread.clone(),
            #[cfg(any(test, not(target_os = "macos")))]
            unanswered: Rc::default(),
        }
    }

    #[cfg(any(test, not(target_os = "macos")))]
    pub fn begin(
        &self,
        from: String,
        suggested: SuggestedName,
        now: Instant,
        answer: impl FnOnce(Option<PathBuf>) + 'static,
    ) {
        let (page, thread) = (self.page, self.thread.clone());
        let download = self.unanswered.borrow().next();
        self.unanswered
            .borrow_mut()
            .keep(download, Box::new(answer));
        let posted = self.post(move |downloads| {
            let written = downloads.begin(from, &suggested, now);
            thread.post(PageJob::SaveTo(page, download, written));
        });
        if !posted {
            self.answer(download, None);
        }
    }

    #[cfg(any(test, not(target_os = "macos")))]
    pub(in super::super) fn answer(
        &self,
        download: u64,
        written: Option<PathBuf>,
    ) {
        let answer = self.unanswered.borrow_mut().take(download);
        if let Some(answer) = answer {
            answer(written);
        }
    }

    #[cfg(any(test, not(target_os = "macos")))]
    pub fn has_ended(
        &self,
        ended: EndedDownload,
    ) {
        self.post(move |downloads| downloads.has_ended(&ended));
    }

    #[cfg(any(test, windows))]
    pub fn was_given_up(
        &self,
        written: PathBuf,
    ) {
        self.post(move |downloads| downloads.was_given_up(&written));
    }

    pub(in super::super) fn close(&self) {
        self.downloads.close();
        #[cfg(any(test, not(target_os = "macos")))]
        self.refuse_what_waits();
    }

    pub(super) fn cut_off(&self) {
        self.post(|downloads| {
            downloads.cut_off();
            downloads.is_gone();
        });
    }

    #[cfg(any(test, not(target_os = "macos")))]
    fn refuse_what_waits(&self) {
        let waiting = self.unanswered.borrow_mut().take_all();
        for answer in waiting {
            answer(None);
        }
    }

    fn post(
        &self,
        job: impl FnOnce(&PageDownloads) + Send + 'static,
    ) -> bool {
        let downloads = self.downloads.clone();
        let posted = self.files.post(move || job(&downloads));
        if let Err(error) = &posted {
            log::error!("a download of an arrow's page is left as it is: {error}");
        }
        posted.is_ok()
    }
}

#[cfg(test)]
mod tests;
