use crate::arrow_details::banner::Action;
use crate::arrow_details::removal::Removal;
use crate::shell::SidebarSide;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuCommand {
    HideSidebar,
    PutSidebarOn(SidebarSide),
    Settings,
    ManageHosts,
    AddHost,
    NewFolder,
    RenameFolder,
    RemoveFolder,
    OpenPage,
    OpenWindow,
    Act(Action),
    MoveToTopLevel,
    MoveToFolder(String),
    MoveToNewFolder,
    ArrowSettings,
    Inspect,
    Remove(Removal),
}
