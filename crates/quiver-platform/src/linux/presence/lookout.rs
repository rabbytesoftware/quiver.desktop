use std::fs::File;
use std::io::Result;
use std::ops::ControlFlow;
use std::os::fd::{AsRawFd as _, RawFd};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::jump_clock::has_jumped;
use super::news::wait_for_news;
use super::screen::Screen;
use crate::presence::{comes_back, Comeback};

const NO_SCREEN: RawFd = -1;

pub(super) struct Lookout<Tell> {
    pub clock: File,
    pub screen: Option<Screen>,
    pub end: UnixStream,
    pub is_hidden: Arc<AtomicBool>,
    pub tell: Tell,
}

impl<Tell: Fn(Comeback)> Lookout<Tell> {
    pub fn keep(mut self) {
        self.look_at_the_windows();
        if let Err(error) = self.hear_until_the_end() {
            log::warn!("a window or a computer that comes back isn't noticed any more: {error}");
        }
        self.is_hidden.store(false, Ordering::Relaxed);
    }

    fn hear_until_the_end(&mut self) -> Result<()> {
        while self.hear()?.is_continue() {}
        Ok(())
    }

    fn hear(&mut self) -> Result<ControlFlow<()>> {
        let screen = self.screen.as_ref().map_or(NO_SCREEN, Screen::descriptor);
        let files = [self.end.as_raw_fd(), self.clock.as_raw_fd(), screen];
        let [is_over, clock_has_news, screen_has_news] = wait_for_news(files)?;
        if is_over {
            return Ok(ControlFlow::Break(()));
        }
        if clock_has_news && has_jumped(&mut self.clock)? {
            (self.tell)(Comeback::Awake);
        }
        if screen_has_news {
            self.hear_the_screen();
        }
        Ok(ControlFlow::Continue(()))
    }

    fn hear_the_screen(&mut self) {
        match self.screen.as_ref().map(Screen::has_news) {
            Some(Ok(true)) => self.look_at_the_windows(),
            Some(Err(_)) => self.lose_the_screen(),
            Some(Ok(false)) | None => {}
        }
    }

    fn look_at_the_windows(&mut self) {
        match self.screen.as_ref().map(Screen::shows_quiver) {
            Some(Ok(is_seen)) => self.note(is_seen),
            Some(Err(_)) => self.lose_the_screen(),
            None => {}
        }
    }

    fn lose_the_screen(&mut self) {
        self.screen = None;
        self.note(true);
    }

    fn note(
        &self,
        is_seen: bool,
    ) {
        if comes_back(&self.is_hidden, is_seen) {
            (self.tell)(Comeback::InSight);
        }
    }
}
