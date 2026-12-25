use super::ListItem;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockKind {
    Text,
    Heading(usize),
    List(Vec<ListItem>),
    Table,
    Whole,
}
