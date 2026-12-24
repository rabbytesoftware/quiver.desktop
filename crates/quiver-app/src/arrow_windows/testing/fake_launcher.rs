use std::sync::Mutex;

use quiver_arrow_host::{HostToWindow, WindowToHost};
use tokio::sync::mpsc::unbounded_channel;

use super::launched::Launched;
use crate::services::{HelperArgs, HelperLauncher, HelperLink, Result};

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

impl HelperLauncher for FakeLauncher {
    fn launch(
        &self,
        args: &HelperArgs,
    ) -> Result<HelperLink> {
        let (to_helper, told) = unbounded_channel();
        let (page, from_helper) = unbounded_channel();
        let mut launched = self.0.lock().unwrap();
        launched.args.push(args.clone());
        launched.told.push(told);
        launched.pages.push(page);
        Ok(HelperLink {
            to_helper,
            from_helper,
            guard: Box::new(()),
        })
    }
}
