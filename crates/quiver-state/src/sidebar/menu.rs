mod arrow_menu;
mod arrow_menu_items;
mod interface;
mod menu_command;
mod menu_item;
mod menu_label;
mod menu_line;

use crate::arrow_details::{ArrowActionKind, ArrowFacts, RunState};
use crate::i18n::en::{arrow, sidebar as text};
use crate::settings::RemoteControl;
use crate::shell::SidebarSide;

pub use arrow_menu::ArrowMenu;
pub use arrow_menu_items::{arrow_menu_items, ArrowMenuItem};
pub use interface::Interface;
pub use menu_command::MenuCommand;
pub use menu_item::MenuItem;
pub use menu_label::MenuLabel;
pub use menu_line::MenuLine;

pub fn sidebar_menu(
    side: SidebarSide,
    remote: RemoteControl,
) -> Vec<MenuLine> {
    let mut pages = vec![MenuLine::named(text::MENU_SETTINGS, MenuCommand::Settings)];
    if remote.is_on() {
        pages.push(MenuLine::named(text::MENU_REMOTE, MenuCommand::ManageHosts));
    }
    MenuLine::separated([
        vec![MenuLine::named(text::MENU_HIDE, MenuCommand::HideSidebar)],
        vec![MenuLine::named(
            text::MENU_NEW_FOLDER,
            MenuCommand::NewFolder,
        )],
        pages,
        vec![MenuLine::Item(MenuItem {
            label: MenuLabel::Text(text::MENU_ON_THE_RIGHT),
            command: MenuCommand::PutSidebarOn(side.opposite()),
            is_checked: side == SidebarSide::Right,
        })],
    ])
}

pub fn folder_menu() -> Vec<MenuLine> {
    MenuLine::separated([
        vec![
            MenuLine::named(text::MENU_RENAME, MenuCommand::RenameFolder),
            MenuLine::named(text::MENU_NEW_FOLDER, MenuCommand::NewFolder),
        ],
        vec![MenuLine::named(
            text::MENU_REMOVE_FOLDER,
            MenuCommand::RemoveFolder,
        )],
    ])
}

pub fn host_menu() -> Vec<MenuLine> {
    vec![
        MenuLine::named(text::MENU_MANAGE_HOSTS, MenuCommand::ManageHosts),
        MenuLine::named(text::MENU_ADD_HOST, MenuCommand::AddHost),
    ]
}

pub fn drop_on_page_menu(facts: &ArrowFacts) -> Vec<MenuLine> {
    let mut lines = vec![
        MenuLine::Heading(MenuLabel::Own(facts.name.clone())),
        MenuLine::named(
            arrow::ACTION_REMOVE_FROM_LIBRARY,
            MenuCommand::Run(ArrowActionKind::RemoveFromLibrary),
        ),
    ];
    if !matches!(facts.state, RunState::Absent | RunState::Removed) {
        lines.push(MenuLine::named(
            text::MENU_UNINSTALL,
            MenuCommand::Run(ArrowActionKind::Uninstall),
        ));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::menu_line::fixtures::written;
    use super::*;
    use crate::arrow_details::facts::fixtures::installed;

    #[test]
    fn the_empty_sidebar_offers_the_sidebar_itself() {
        for (side, remote, expected) in [
            (
                SidebarSide::Left,
                RemoteControl::Off,
                "Hide Sidebar|-|New folder|-|Settings…|-|Sidebar on the Right",
            ),
            (
                SidebarSide::Right,
                RemoteControl::On,
                "Hide Sidebar|-|New folder|-|Settings…|Remote…|-|✓Sidebar on the Right",
            ),
        ] {
            let menu = sidebar_menu(side, remote);
            assert_eq!(written(&menu), expected);
            assert_eq!(
                menu.last().and_then(MenuLine::command),
                Some(&MenuCommand::PutSidebarOn(side.opposite()))
            );
        }
    }

    #[test]
    fn a_folder_and_a_host_have_their_own_menus() {
        for (menu, expected) in [
            (folder_menu(), "Rename|New folder|-|Remove folder"),
            (host_menu(), "Manage hosts…|Add host…"),
        ] {
            assert_eq!(written(&menu), expected);
        }
    }

    #[test]
    fn a_row_dropped_on_the_page_can_leave_the_library_or_the_disk() {
        for (state, expected) in [
            (RunState::Absent, "[Caddy]|Remove from Library"),
            (RunState::Removed, "[Caddy]|Remove from Library"),
            (RunState::Ready, "[Caddy]|Remove from Library|Uninstall…"),
        ] {
            assert_eq!(written(&drop_on_page_menu(&installed(state))), expected);
        }
    }
}
