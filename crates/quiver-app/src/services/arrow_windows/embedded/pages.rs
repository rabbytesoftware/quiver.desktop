use std::collections::HashMap;

use gpui::AnyWindowHandle;
use quiver_arrow_host::WindowToHost;

use super::page::look::PageLook;
use super::page::{Page, PageWork};
use super::page_job::PageJob;
#[cfg(target_os = "linux")]
use crate::services::gtk_thread;

#[derive(Default)]
pub(crate) struct Pages {
    open: HashMap<u64, Page>,
    look: PageLook,
}

impl Pages {
    pub(super) fn run(
        &mut self,
        job: PageJob,
    ) {
        match job {
            PageJob::Open(work) => self.open(*work),
            PageJob::Destroy(id) => {
                self.open.remove(&id);
            }
            PageJob::Tell(id, message) => {
                self.with_page(id, |page| page.hear(message));
            }
            PageJob::Draw(id) => self.with_page(id, |page| page.native().draw()),
            PageJob::Load(id, url) => self.with_page(id, |page| page.load(&url)),
            PageJob::Wear(look) => self.wear(look),
            PageJob::Rescale(window, scale) => self.rescale(window, scale),
            PageJob::SaveTo(id, download, written) => {
                self.with_page(id, |page| page.save_to(download, written));
            }
            #[cfg(windows)]
            PageJob::AnswerDialog(id, given) => {
                self.with_page(id, |page| page.answer_dialog(given))
            }
            PageJob::EndAll => self.open.clear(),
            #[cfg(target_os = "linux")]
            PageJob::Settle(done) => gtk_thread::after_what_was_queued(move || {
                done.send(()).ok();
            }),
        }
    }

    fn open(
        &mut self,
        work: PageWork,
    ) {
        let (id, events) = (work.id, work.events.clone());
        let name = work.speaker.name.clone();
        let outcome = match Page::open(work, self.look) {
            Ok(page) => {
                self.open.insert(id, page);
                vec![WindowToHost::Ready]
            }
            Err(error) => {
                log::error!("could not open the page of {name}: {error}");
                vec![WindowToHost::Failed, WindowToHost::Gone]
            }
        };
        for message in outcome {
            events.send(message).ok();
        }
    }

    fn with_page(
        &mut self,
        id: u64,
        act: impl FnOnce(&mut Page),
    ) {
        if let Some(page) = self.open.get_mut(&id) {
            act(page);
        }
    }

    fn wear(
        &mut self,
        look: PageLook,
    ) {
        self.look = look;
        for page in self.open.values() {
            page.native().wear(look);
        }
    }

    fn rescale(
        &self,
        window: AnyWindowHandle,
        scale: f32,
    ) {
        let moved = self
            .open
            .values()
            .filter(|page| page.parent().window() == window);
        for page in moved {
            page.parent().rescale(scale);
            page.place_again();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use quiver_platform::PageSpeaker;
    use tokio::sync::mpsc::unbounded_channel;

    use super::*;
    use crate::services::arrow_windows::embedded::files_thread::FilesThread;
    use crate::services::arrow_windows::embedded::parent::ParentHandle;
    use crate::services::arrow_windows::embedded::thread::FakeThread;

    #[test]
    fn a_page_that_cannot_be_made_says_it_failed() {
        let (events, mut heard) = unbounded_channel();
        let work = PageWork {
            id: 7,
            url: "arrow-app://ab.localhost/".to_owned(),
            parent: ParentHandle::nowhere(),
            speaker: PageSpeaker::default(),
            places: Default::default(),
            files: FilesThread::start().unwrap(),
            events,
            asks: unbounded_channel().0,
            thread: Arc::new(FakeThread::new().0),
        };
        let mut pages = Pages::default();
        pages.run(PageJob::Open(Box::new(work)));
        let said = [heard.try_recv(), heard.try_recv()];
        assert_eq!(said, [Ok(WindowToHost::Failed), Ok(WindowToHost::Gone)]);
        assert!(pages.open.is_empty());
    }
}
