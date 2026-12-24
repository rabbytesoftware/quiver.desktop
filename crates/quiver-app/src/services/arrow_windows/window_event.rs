#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowEvent {
    Closed { namespace: String },
    Evicted { namespace: String },
}
