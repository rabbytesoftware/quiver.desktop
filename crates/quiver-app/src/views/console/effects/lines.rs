use quiver_core_client::console::FrameSink;
use tokio::sync::mpsc::UnboundedSender;

pub(super) struct Lines(pub(super) UnboundedSender<String>);

impl FrameSink for Lines {
    fn send(
        &self,
        frame: String,
    ) {
        if self.0.send(frame).is_err() {
            log::debug!("a command of the console said something after it was dropped");
        }
    }
}
