#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DropMark {
    Above(String),
    Below(String),
    AfterFold(String),
    Into(String),
    AfterTheRows,
}
