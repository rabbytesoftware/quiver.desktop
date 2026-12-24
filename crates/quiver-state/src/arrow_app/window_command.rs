#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowCommand {
    Open(String),
    BringForward(String),
    Close(String),
}
