use serde_json::Value;
use tokio::sync::oneshot;

pub(super) enum Cmd {
    Seed {
        generation: u64,
        done: oneshot::Sender<()>,
    },
    Frame(Value),
    Stop,
}
