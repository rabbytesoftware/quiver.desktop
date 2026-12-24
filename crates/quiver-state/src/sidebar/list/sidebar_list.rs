use super::{ListNotice, SidebarRow};

#[derive(Clone, Debug, PartialEq)]
pub struct SidebarList {
    pub rows: Vec<SidebarRow>,
    pub notice: Option<ListNotice>,
}
