use quiver_arrow_host::{HostToWindow, PageAnswers};
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::oneshot;

pub(super) struct Window {
    pub generation: u64,
    pub to_page: UnboundedSender<HostToWindow>,
    pub _answers: PageAnswers,
    pub _open: oneshot::Sender<()>,
    pub _guard: Box<dyn Send>,
}
