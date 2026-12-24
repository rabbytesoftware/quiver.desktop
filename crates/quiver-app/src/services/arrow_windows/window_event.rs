#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowEvent {
    Closed { namespace: String },
    Failed { namespace: String },
    Evicted { namespace: String },
}
