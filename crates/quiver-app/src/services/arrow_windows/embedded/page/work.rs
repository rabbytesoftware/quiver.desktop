use std::sync::Arc;

use quiver_arrow_host::WindowToHost;
use quiver_platform::PageSpeaker;
use tokio::sync::mpsc::UnboundedSender;

use crate::services::arrow_windows::embedded::asks::Asks;
use crate::services::arrow_windows::embedded::files_thread::FilesThread;
use crate::services::arrow_windows::embedded::parent::ParentHandle;
use crate::services::arrow_windows::embedded::thread::PageThread;
use crate::services::arrow_windows::embedded::Places;

#[derive(Clone)]
pub(in super::super) struct PageWork {
    pub id: u64,
    pub url: String,
    pub parent: ParentHandle,
    pub speaker: PageSpeaker,
    pub events: UnboundedSender<WindowToHost>,
    pub places: Places,
    pub files: FilesThread,
    pub asks: Asks,
    pub thread: Arc<dyn PageThread>,
}
