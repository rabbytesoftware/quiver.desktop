use super::SidebarRow;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SidebarList {
    pub rows: Vec<SidebarRow>,
    pub is_unreachable: bool,
    pub is_unread: bool,
}

impl SidebarList {
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty() && !self.is_unread && !self.is_unreachable
    }
}
