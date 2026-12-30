#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DropTarget {
    TopRow(String),
    FolderedRow(String),
    Folder(String),
    EmptySpace,
}
