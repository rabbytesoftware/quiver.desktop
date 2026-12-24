mod arrow_menu;
mod arrow_now;
mod list_state;
mod menu_command;
mod menu_item;
mod menu_label;
mod menu_line;
mod row_menu;

use crate::arrow_details::removal::{offered_removals, Removal};
use crate::domain::{ArrowDetail, DownloadJob};
use crate::i18n::en::{arrow, sidebar as text};
use crate::settings::RemoteControl;
use crate::shell::SidebarSide;

pub use arrow_menu::ArrowMenu;
pub use arrow_now::ArrowNow;
pub use list_state::ListState;
pub use menu_command::MenuCommand;
pub use menu_item::MenuItem;
pub use menu_label::MenuLabel;
pub use menu_line::MenuLine;

pub fn sidebar_menu(
    side: SidebarSide,
    remote: RemoteControl,
    list: ListState,
) -> Vec<MenuLine> {
    let mut pages = vec![MenuLine::named(text::MENU_SETTINGS, MenuCommand::Settings)];
    if remote.is_on() {
        pages.push(MenuLine::named(text::MENU_REMOTE, MenuCommand::ManageHosts));
    }
    MenuLine::separated([
        vec![MenuLine::named(text::MENU_HIDE, MenuCommand::HideSidebar)],
        vec![new_folder(list)],
        pages,
        vec![MenuLine::Item(MenuItem {
            label: MenuLabel::Text(text::MENU_ON_THE_RIGHT),
            command: MenuCommand::PutSidebarOn(side.opposite()),
            is_checked: side == SidebarSide::Right,
        })],
    ])
}

fn new_folder(list: ListState) -> MenuLine {
    match list {
        ListState::InUse => MenuLine::named(text::MENU_NEW_FOLDER, MenuCommand::NewFolder),
        ListState::Still => MenuLine::Off(MenuLabel::Text(text::MENU_NEW_FOLDER)),
    }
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

fn removing(removal: Removal) -> MenuLine {
    match removal {
        Removal::Uninstall => MenuLine::named(text::MENU_UNINSTALL, MenuCommand::Uninstall),
        Removal::RemoveFromLibrary => MenuLine::named(
            arrow::ACTION_REMOVE_FROM_LIBRARY,
            MenuCommand::RemoveFromLibrary,
        ),
    }
}

pub fn drop_on_page_menu(
    detail: &ArrowDetail,
    job: Option<&DownloadJob>,
) -> Option<Vec<MenuLine>> {
    let removals = offered_removals(detail, job);
    if removals.is_empty() {
        return None;
    }
    let mut lines = vec![MenuLine::Heading(MenuLabel::Own(detail.name.clone()))];
    lines.extend(removals.into_iter().map(removing));
    Some(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::example_game::game;
    use crate::domain::ArrowState;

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
            sidebar_menu(SidebarSide::Left, RemoteControl::Off, ListState::InUse),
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
            sidebar_menu(SidebarSide::Right, RemoteControl::On, ListState::InUse),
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
    fn a_folder_is_added_only_to_a_list_that_is_in_use() {
        let offered = |list| {
            let lines = sidebar_menu(SidebarSide::Left, RemoteControl::Off, list);
            lines[2].clone()
        };
        assert_eq!(
            [ListState::InUse, ListState::Still].map(offered),
            [
                MenuLine::named(text::MENU_NEW_FOLDER, MenuCommand::NewFolder),
                MenuLine::Off(MenuLabel::Text(text::MENU_NEW_FOLDER)),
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
    fn a_row_dropped_on_the_page_offers_what_its_settings_offer() {
        let heading = || MenuLine::Heading(MenuLabel::Own(game(ArrowState::Ready).name));
        let remove = MenuLine::named(
            arrow::ACTION_REMOVE_FROM_LIBRARY,
            MenuCommand::RemoveFromLibrary,
        );
        let uninstall = MenuLine::named(text::MENU_UNINSTALL, MenuCommand::Uninstall);
        for (state, expected) in [
            (ArrowState::Absent, Some(vec![heading(), remove])),
            (ArrowState::Ready, Some(vec![heading(), uninstall])),
            (ArrowState::Running, None),
        ] {
            assert_eq!(drop_on_page_menu(&game(state), None), expected, "{state:?}");
        }
    }
}
