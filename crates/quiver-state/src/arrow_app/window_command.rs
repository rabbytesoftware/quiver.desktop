#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowCommand {
    Open(String),
    BringForward(String),
    Reload(String),
    Close(String),
}
