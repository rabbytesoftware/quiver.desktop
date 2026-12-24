//! Sidebar logic: primary navigation, the arrow list, the row context menu and the resize handle
//! (port of `src/features/sidebar`). Rendering lives in `quiver-ui`.

mod destination;
mod list;
mod menu;
mod nav;
mod overview;
mod resize;

pub use destination::{active_destination, Destination, DESTINATIONS};
pub use list::{
    build_list, ArrowRow, FolderRow, ListInput, ListNotice, RowChildren, SidebarList, SidebarRow,
};
pub use menu::{
    arrow_menu_items, drop_on_page_menu, folder_menu, host_menu, sidebar_menu, ArrowMenu,
    ArrowMenuItem, Interface, MenuCommand, MenuItem, MenuLabel, MenuLine,
};
pub use nav::{Mode, ModeLabels};
pub use overview::{
    host_tabs, HostSlide, HostSwipe, HostTab, ListRest, Overview, OverviewEvent, OverviewPull,
    PullStep, WheelPhase, WheelSample,
};
pub use resize::{KeyStep, ResizeDrag, ResizeKey};
