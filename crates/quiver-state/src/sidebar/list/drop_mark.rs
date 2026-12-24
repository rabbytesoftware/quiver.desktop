#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DropMark {
    Above(String),
    Below(String),
    Into(String),
    AfterTheRows,
}
