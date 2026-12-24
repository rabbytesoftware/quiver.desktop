use super::ProtocolRequest;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowToHost {
    Ready,
    Closed,
    Failed,
    ProtocolRequest(ProtocolRequest),
    Shim { json: String },
    NotSaved { name: Option<String> },
}
