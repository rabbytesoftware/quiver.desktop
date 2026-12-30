use gpui::{Menu, MenuItem, OsAction, SystemMenuType};
use quiver_platform::menu::{macos_menu, MenuAction, MenuItemSpec, SubmenuSpec};

use super::actions::{
    CloseWindow, Copy, Cut, HideApp, HideOthers, Minimize, Paste, Quit, SelectAll, ShowAbout,
    ShowAll,
};

pub(super) fn menus() -> Vec<Menu> {
    macos_menu().submenus.into_iter().map(menu).collect()
}

fn menu(spec: SubmenuSpec) -> Menu {
    Menu {
        name: spec.title.into(),
        items: spec.items.into_iter().map(entry).collect(),
    }
}

fn entry(spec: MenuItemSpec) -> MenuItem {
    match spec {
        MenuItemSpec::Action { action, label, .. } => item(action, label),
        MenuItemSpec::Separator => MenuItem::separator(),
    }
}

fn item(
    action: MenuAction,
    label: &'static str,
) -> MenuItem {
    match action {
        MenuAction::Quit => MenuItem::action(label, Quit),
        MenuAction::Hide => MenuItem::action(label, HideApp),
        MenuAction::HideOthers => MenuItem::action(label, HideOthers),
        MenuAction::ShowAll => MenuItem::action(label, ShowAll),
        MenuAction::Minimize => MenuItem::action(label, Minimize),
        MenuAction::CloseWindow => MenuItem::action(label, CloseWindow),
        MenuAction::Cut => MenuItem::os_action(label, Cut, OsAction::Cut),
        MenuAction::Copy => MenuItem::os_action(label, Copy, OsAction::Copy),
        MenuAction::Paste => MenuItem::os_action(label, Paste, OsAction::Paste),
        MenuAction::SelectAll => MenuItem::os_action(label, SelectAll, OsAction::SelectAll),
        MenuAction::About => MenuItem::action(label, ShowAbout),
        MenuAction::Services => MenuItem::os_submenu(label, SystemMenuType::Services),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_keeps_the_three_submenus_and_every_item() {
        let shape: Vec<_> = menus()
            .iter()
            .map(|menu| (menu.name.to_string(), menu.items.len()))
            .collect();
        let wanted: Vec<_> = macos_menu()
            .submenus
            .iter()
            .map(|submenu| (submenu.title.to_owned(), submenu.items.len()))
            .collect();
        assert_eq!(shape, wanted);
    }

    #[test]
    fn the_edit_items_are_the_system_s_own() {
        let menus = menus();
        let edit = &menus[1];
        let system: Vec<_> = edit
            .items
            .iter()
            .filter_map(|item| match item {
                MenuItem::Action {
                    name,
                    os_action: Some(_),
                    ..
                } => Some(name.to_string()),
                _ => None,
            })
            .collect();
        assert_eq!(system, ["Cut", "Copy", "Paste", "Select All"]);
    }

    #[test]
    fn about_and_services_are_the_system_s_own_and_open_no_settings() {
        let menus = menus();
        let [MenuItem::Action { name, action, .. }, _, MenuItem::SystemMenu(services), ..] =
            menus[0].items.as_slice()
        else {
            panic!("the first menu starts with About and Services");
        };
        assert_eq!(name.as_ref(), "About Quiver");
        assert!(action.partial_eq(&ShowAbout));
        assert_eq!(services.name.as_ref(), "Services");
    }
}
