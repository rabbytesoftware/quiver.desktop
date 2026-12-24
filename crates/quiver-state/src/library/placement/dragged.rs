#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dragged {
    Arrow(String),
    Folder(String),
}
