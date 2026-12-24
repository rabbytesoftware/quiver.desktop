use std::collections::HashMap;

use gpui::AnyWindowHandle;
use quiver_arrow_host::{HostToWindow, WindowToHost};

use super::open_page::OpenPage;
use super::page::look::PageLook;
use super::page::{Page, PageHome, PageWork};
use super::page_job::PageJob;
use super::parent::ParentHandle;

const NO_WINDOW: &str = "the window is not open";

#[derive(Default)]
pub(crate) struct Pages {
    open: HashMap<u64, OpenPage>,
    look: PageLook,
}

impl Pages {
    pub(super) fn run(
        &mut self,
        job: PageJob,
        main: Option<&ParentHandle>,
    ) {
        match job {
            PageJob::Open(work) => self.open(*work, main),
            PageJob::Tell(id, HostToWindow::Close) | PageJob::Destroy(id) => {
                self.open.remove(&id);
            }
            PageJob::Tell(id, message) => {
                self.with_page(id, |open| open.hear(message));
            }
            PageJob::Draw(id) => self.with_page(id, |open| open.page.native().draw()),
            PageJob::Load(id, url) => self.with_page(id, |open| open.page.load(&url)),
            PageJob::Wear(look) => self.wear(look),
            PageJob::Rescale(window, scale) => self.rescale(window, scale),
            #[cfg(target_os = "macos")]
            PageJob::EndDialogs(done) => {
                self.end_dialogs();
                done.send(()).ok();
            }
            #[cfg(target_os = "linux")]
            PageJob::Settle(done) => {
                done.send(()).ok();
            }
        }
    }

    #[cfg(target_os = "linux")]
    pub(super) fn at_turn(
        &self,
        id: u64,
        turn: u64,
    ) -> Option<&OpenPage> {
        self.open.get(&id).filter(|open| open.turn == turn)
    }

    fn open(
        &mut self,
        work: PageWork,
        main: Option<&ParentHandle>,
    ) {
        let (id, events) = (work.id, work.events.clone());
        let name = work.speaker.name.clone();
        let outcome = match opened(work, main, self.look) {
            Ok(page) => {
                let open = OpenPage {
                    #[cfg(target_os = "linux")]
                    id,
                    page,
                    turn: 0,
                };
                self.open.insert(id, open);
                WindowToHost::Ready
            }
            Err(error) => {
                log::error!("could not open the page of {name}: {error}");
                WindowToHost::Failed
            }
        };
        events.send(outcome).ok();
    }

    fn with_page(
        &mut self,
        id: u64,
        act: impl FnOnce(&mut OpenPage),
    ) {
        if let Some(open) = self.open.get_mut(&id) {
            act(open);
        }
    }

    fn wear(
        &mut self,
        look: PageLook,
    ) {
        self.look = look;
        for open in self.open.values() {
            open.page.native().wear(look);
        }
    }

    #[cfg(target_os = "macos")]
    fn end_dialogs(&self) {
        for open in self.open.values() {
            open.page.native().end_dialogs();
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
            .filter(|open| open.page.parent().window() == window);
        for open in moved {
            open.page.parent().rescale(scale);
            open.page.place_again();
        }
    }
}

fn opened(
    work: PageWork,
    main: Option<&ParentHandle>,
    look: PageLook,
) -> Result<Page, String> {
    let parent = match &work.home {
        PageHome::MainWindow => main.cloned().ok_or(NO_WINDOW)?,
        PageHome::Own(parent) => parent.clone(),
    };
    Page::open(work, &parent, look)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use quiver_platform::PageSpeaker;
    use tokio::sync::mpsc::unbounded_channel;

    use super::*;
    use crate::services::arrow_windows::embedded::thread::FakeThread;

    #[cfg(target_os = "macos")]
    #[test]
    fn quitting_hears_that_every_dialog_has_ended() {
        let (done, mut waited) = tokio::sync::oneshot::channel();
        Pages::default().run(PageJob::EndDialogs(done), None);
        assert_eq!(waited.try_recv(), Ok(()));
    }

    #[test]
    fn a_page_that_cannot_be_made_says_it_failed() {
        let (events, mut heard) = unbounded_channel();
        let work = PageWork {
            id: 7,
            url: "arrow-app://ab.localhost/".to_owned(),
            home: PageHome::MainWindow,
            speaker: PageSpeaker::default(),
            events,
            asks: unbounded_channel().0,
            thread: Arc::new(FakeThread::new().0),
        };
        let mut pages = Pages::default();
        pages.run(PageJob::Open(Box::new(work)), None);
        assert_eq!(heard.try_recv(), Ok(WindowToHost::Failed));
        assert!(pages.open.is_empty());
    }
}
