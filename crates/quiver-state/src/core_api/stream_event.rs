use super::CloseInfo;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamEvent {
    Message(String),
    Closed(Option<CloseInfo>),
}
