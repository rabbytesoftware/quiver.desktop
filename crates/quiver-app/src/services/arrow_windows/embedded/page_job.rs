use std::path::PathBuf;

use gpui::AnyWindowHandle;
use quiver_arrow_host::HostToWindow;

use super::page::look::PageLook;
use super::page::PageWork;

pub(crate) enum PageJob {
    Open(Box<PageWork>),
    Tell(u64, HostToWindow),
    Draw(u64),
    Load(u64, String),
    Destroy(u64),
    Wear(PageLook),
    Rescale(AnyWindowHandle, f32),
    SaveTo(u64, u64, Option<PathBuf>),
    #[cfg(windows)]
    AnswerDialog(u64, Option<String>),
    EndAll,
    #[cfg(target_os = "linux")]
    Settle(tokio::sync::oneshot::Sender<()>),
}
