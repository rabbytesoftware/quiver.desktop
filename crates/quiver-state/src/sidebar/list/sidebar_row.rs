use super::{ArrowRow, FolderRow};

#[derive(Clone, Debug, PartialEq)]
pub enum SidebarRow {
    Folder(FolderRow),
    Arrow(Box<ArrowRow>),
}
