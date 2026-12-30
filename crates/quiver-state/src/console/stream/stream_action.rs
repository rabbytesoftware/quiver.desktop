use crate::console::entries::StreamState;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum StreamAction {
    Open { path: String, attempt: u64 },
    Close { attempt: u64 },
    Wait { ms: u64 },
    CancelWait,
    State(StreamState),
}
