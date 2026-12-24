#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowEvent {
    Closed {
        namespace: String,
    },
    Failed {
        namespace: String,
    },
    NotSaved {
        namespace: String,
        name: Option<String>,
    },
}
