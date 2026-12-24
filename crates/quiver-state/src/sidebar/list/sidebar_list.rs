use super::SidebarRow;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SidebarList {
    pub rows: Vec<SidebarRow>,
    pub is_unreachable: bool,
}
