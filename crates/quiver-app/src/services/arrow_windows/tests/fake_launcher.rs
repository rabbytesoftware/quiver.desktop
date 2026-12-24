use std::sync::Mutex;

use tokio::sync::mpsc::unbounded_channel;
use tokio::sync::oneshot;

use super::fake_page::FakePage;
use super::kill_signal::KillSignal;
use crate::services::{Error, PageArgs, PageChannels, PageLauncher, Result};

#[derive(Default)]
pub(super) struct FakeLauncher {
    pub launched: Mutex<Vec<FakePage>>,
    pub fail: Mutex<bool>,
}

impl FakeLauncher {
    pub fn take(
        &self,
        index: usize,
    ) -> FakePage {
        self.launched.lock().unwrap().remove(index)
    }

    pub fn count(&self) -> usize {
        self.launched.lock().unwrap().len()
    }
}

impl PageLauncher for FakeLauncher {
    fn launch(
        &self,
        args: &PageArgs,
    ) -> Result<PageChannels> {
        if *self.fail.lock().unwrap() {
            return Err(Error::Page("no helper binary".into()));
        }
        let (to_page, from_host) = unbounded_channel();
        let (to_host, from_page) = unbounded_channel();
        let (kill_tx, killed) = oneshot::channel();
        self.launched.lock().unwrap().push(FakePage {
            args: args.clone(),
            from_host,
            to_host,
            killed,
        });
        Ok(PageChannels {
            to_page,
            from_page,
            guard: Box::new(KillSignal(Some(kill_tx))),
        })
    }
}
