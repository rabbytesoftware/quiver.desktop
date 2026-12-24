use quiver_arrow_host::{HostToWindow, PageAnswers};
use tokio::sync::mpsc::UnboundedSender;
use tokio::task::JoinHandle;

pub(super) struct Window {
    pub generation: u64,
    pub to_helper: UnboundedSender<HostToWindow>,
    pub _answers: PageAnswers,
    pub pump: JoinHandle<()>,
    pub _guard: Box<dyn Send>,
}
