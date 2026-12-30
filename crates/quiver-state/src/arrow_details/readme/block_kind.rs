use super::{InlinePiece, ListItem};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockKind {
    Text,
    WithCode(Vec<InlinePiece>),
    Heading(usize),
    List(Vec<ListItem>),
    Table,
}
