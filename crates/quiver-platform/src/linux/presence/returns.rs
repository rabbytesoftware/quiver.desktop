use std::os::unix::net::UnixStream;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use super::jump_clock::jump_clock;
use super::lookout::Lookout;
use super::screen::Screen;
use crate::presence::Comeback;
use crate::{Error, Result};

#[derive(Debug)]
pub struct Returns {
    end: Option<UnixStream>,
    thread: Option<JoinHandle<()>>,
}

impl Returns {
    pub(super) fn told_to(
        is_hidden: Arc<AtomicBool>,
        tell: impl Fn(Comeback) + Send + Sync + 'static,
    ) -> Result<Self> {
        let clock = jump_clock().map_err(failed)?;
        let (end, ended) = UnixStream::pair().map_err(failed)?;
        let thread = thread::Builder::new()
            .name("quiver-presence".to_owned())
            .spawn(move || {
                let lookout = Lookout {
                    clock,
                    screen: Screen::connect(),
                    end: ended,
                    is_hidden,
                    tell,
                };
                lookout.keep();
            })
            .map_err(failed)?;
        Ok(Self {
            end: Some(end),
            thread: Some(thread),
        })
    }
}

impl Drop for Returns {
    fn drop(&mut self) {
        drop(self.end.take());
        if let Some(thread) = self.thread.take() {
            thread.join().ok();
        }
    }
}

fn failed(error: std::io::Error) -> Error {
    Error::Waking(error.to_string())
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use super::*;

    #[test]
    fn the_thread_ends_with_its_owner() {
        let (told, tells) = channel();
        let returns = Returns::told_to(Arc::default(), move |comeback| {
            told.send(comeback).ok();
        });
        drop(returns.unwrap());
        assert!(tells.recv().is_err());
    }
}
