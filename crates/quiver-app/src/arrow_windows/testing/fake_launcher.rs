use std::sync::Mutex;

use quiver_arrow_host::{HostToWindow, WindowToHost};
use tokio::sync::mpsc::unbounded_channel;

use super::launched::Launched;
use crate::services::{PageArgs, PageChannels, PageLauncher, Result};

#[derive(Default)]
pub struct FakeLauncher(Mutex<Launched>);

impl FakeLauncher {
    pub fn titles(&self) -> Vec<String> {
        let launched = self.0.lock().unwrap();
        launched
            .args
            .iter()
            .map(|args| args.title.clone())
            .collect()
    }

    pub fn told(&self) -> Vec<HostToWindow> {
        let mut launched = self.0.lock().unwrap();
        std::iter::from_fn(|| launched.told[0].try_recv().ok())
            .filter(|message| !matches!(message, HostToWindow::Bounds(_)))
            .collect()
    }

    pub fn page_says(
        &self,
        message: WindowToHost,
    ) {
        let launched = self.0.lock().unwrap();
        launched.pages[0].send(message).unwrap();
    }
}

impl PageLauncher for FakeLauncher {
    fn launch(
        &self,
        args: &PageArgs,
    ) -> Result<PageChannels> {
        let (to_page, told) = unbounded_channel();
        let (page, from_page) = unbounded_channel();
        let mut launched = self.0.lock().unwrap();
        launched.args.push(args.clone());
        launched.told.push(told);
        launched.pages.push(page);
        Ok(PageChannels {
            to_page,
            from_page,
            guard: Box::new(()),
        })
    }
}
