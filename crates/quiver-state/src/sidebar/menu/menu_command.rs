use crate::arrow_details::ArrowActionKind;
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
    Run(ArrowActionKind),
    RunMethod(String),
    MoveToTopLevel,
    MoveToFolder(String),
    MoveToNewFolder,
    ArrowSettings,
    Inspect,
}
