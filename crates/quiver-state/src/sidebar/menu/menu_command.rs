use crate::arrow_details::banner::Action;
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
    RemoveFromLibrary,
    Uninstall,
    MoveToTopLevel,
    MoveToFolder(String),
    MoveToNewFolder,
    ArrowSettings,
    Inspect,
}
