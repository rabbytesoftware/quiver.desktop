mod arrow_menu;
mod arrow_now;
mod menu_command;
mod menu_item;
mod menu_label;
mod menu_line;
mod row_menu;

use crate::arrow_details::RunState;
use crate::domain::{is_quiver_own_component, ArrowEntry};
use crate::i18n::en::{arrow, sidebar as text};
use crate::settings::RemoteControl;
use crate::shell::SidebarSide;

pub use arrow_menu::ArrowMenu;
pub use arrow_now::ArrowNow;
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

pub fn drop_on_page_menu(row: &ArrowEntry) -> Option<Vec<MenuLine>> {
    if is_quiver_own_component(&row.namespace) {
        return None;
    }
    let mut lines = vec![
        MenuLine::Heading(MenuLabel::Own(row.name.clone())),
        MenuLine::named(
            arrow::ACTION_REMOVE_FROM_LIBRARY,
            MenuCommand::RemoveFromLibrary,
        ),
    ];
    if RunState::from(row.state).is_installed() {
        lines.push(MenuLine::named(
            text::MENU_UNINSTALL,
            MenuCommand::Uninstall,
        ));
    }
    Some(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ArrowState;
    use crate::library::fixtures::plain;

    fn caddy(state: ArrowState) -> ArrowEntry {
        ArrowEntry {
            name: "Caddy".into(),
            state,
            ..plain("github.com/rabbyte/caddy@stable")
        }
    }

    fn sidebar_on_the_right(
        command: MenuCommand,
        is_checked: bool,
    ) -> MenuLine {
        MenuLine::Item(MenuItem {
            label: MenuLabel::Text(text::MENU_ON_THE_RIGHT),
            command,
            is_checked,
        })
    }

    #[test]
    fn the_empty_sidebar_offers_the_sidebar_itself() {
        let hide = MenuLine::named(text::MENU_HIDE, MenuCommand::HideSidebar);
        let new_folder = MenuLine::named(text::MENU_NEW_FOLDER, MenuCommand::NewFolder);
        let settings = MenuLine::named(text::MENU_SETTINGS, MenuCommand::Settings);
        let remote = MenuLine::named(text::MENU_REMOTE, MenuCommand::ManageHosts);
        assert_eq!(
            sidebar_menu(SidebarSide::Left, RemoteControl::Off),
            [
                hide.clone(),
                MenuLine::Separator,
                new_folder.clone(),
                MenuLine::Separator,
                settings.clone(),
                MenuLine::Separator,
                sidebar_on_the_right(MenuCommand::PutSidebarOn(SidebarSide::Right), false),
            ]
        );
        assert_eq!(
            sidebar_menu(SidebarSide::Right, RemoteControl::On),
            [
                hide,
                MenuLine::Separator,
                new_folder,
                MenuLine::Separator,
                settings,
                remote,
                MenuLine::Separator,
                sidebar_on_the_right(MenuCommand::PutSidebarOn(SidebarSide::Left), true),
            ]
        );
    }

    #[test]
    fn a_folder_is_renamed_or_removed_from_its_own_menu() {
        assert_eq!(
            folder_menu(),
            [
                MenuLine::named(text::MENU_RENAME, MenuCommand::RenameFolder),
                MenuLine::named(text::MENU_NEW_FOLDER, MenuCommand::NewFolder),
                MenuLine::Separator,
                MenuLine::named(text::MENU_REMOVE_FOLDER, MenuCommand::RemoveFolder),
            ]
        );
    }

    #[test]
    fn the_host_button_leads_to_the_hosts() {
        assert_eq!(
            host_menu(),
            [
                MenuLine::named(text::MENU_MANAGE_HOSTS, MenuCommand::ManageHosts),
                MenuLine::named(text::MENU_ADD_HOST, MenuCommand::AddHost),
            ]
        );
    }

    #[test]
    fn a_row_dropped_on_the_page_can_leave_the_library_or_be_uninstalled() {
        let heading = MenuLine::Heading(MenuLabel::Own("Caddy".into()));
        let remove = MenuLine::named(
            arrow::ACTION_REMOVE_FROM_LIBRARY,
            MenuCommand::RemoveFromLibrary,
        );
        let uninstall = MenuLine::named(text::MENU_UNINSTALL, MenuCommand::Uninstall);
        let not_installed = vec![heading.clone(), remove.clone()];
        let is_installed = vec![heading, remove, uninstall];
        for (state, expected) in [
            (ArrowState::Absent, &not_installed),
            (ArrowState::Installing, &not_installed),
            (ArrowState::Removed, &not_installed),
            (ArrowState::Ready, &is_installed),
        ] {
            let menu = drop_on_page_menu(&caddy(state));
            assert_eq!(menu.as_ref(), Some(expected), "{state:?}");
        }
    }

    #[test]
    fn quivers_own_arrows_have_no_menu_when_dropped_on_the_page() {
        for namespace in [
            "github.com/rabbytesoftware/quiver.desktop@stable",
            "github.com/rabbytesoftware/quiver.core@stable",
        ] {
            let own = ArrowEntry {
                namespace: namespace.into(),
                ..caddy(ArrowState::Ready)
            };
            assert_eq!(drop_on_page_menu(&own), None, "{namespace}");
        }
    }
}
