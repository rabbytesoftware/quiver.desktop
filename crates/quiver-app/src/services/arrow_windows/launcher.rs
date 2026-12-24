use quiver_arrow_host::{HostToWindow, WindowToHost};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use super::embedded::PageHome;
use crate::services::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelperArgs {
    pub url: String,
    pub title: String,
    pub home: PageHome,
}

pub struct HelperLink {
    pub to_helper: UnboundedSender<HostToWindow>,
    pub from_helper: UnboundedReceiver<WindowToHost>,
    pub guard: Box<dyn Send>,
}

pub trait HelperLauncher: Send + Sync {
    fn launch(
        &self,
        args: &HelperArgs,
    ) -> Result<HelperLink>;
}
