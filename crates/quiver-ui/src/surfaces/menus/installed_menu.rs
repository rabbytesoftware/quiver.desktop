use std::rc::Rc;

use gpui::{App, Global, Window};

use crate::surfaces::menus::menu_line::MenuLine;
use crate::surfaces::menus::menu_place::MenuPlace;
use crate::surfaces::menus::system_menu::SystemMenu;

struct InstalledMenu(Rc<dyn SystemMenu>);

impl Global for InstalledMenu {}

pub fn install_menu(
    cx: &mut App,
    menu: impl SystemMenu + 'static,
) {
    cx.set_global(InstalledMenu(Rc::new(menu)));
}

pub fn open_menu(
    place: MenuPlace,
    lines: Vec<MenuLine>,
    on_pick: impl FnOnce(usize, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let on_close = |picked: Option<usize>, window: &mut Window, cx: &mut App| {
        if let Some(line) = picked {
            on_pick(line, window, cx);
        }
    };
    open_menu_until_closed(place, lines, on_close, window, cx);
}

pub fn open_menu_until_closed(
    place: MenuPlace,
    lines: Vec<MenuLine>,
    on_close: impl FnOnce(Option<usize>, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(menu) = cx.try_global::<InstalledMenu>() else {
        log::warn!("no system menu is installed, so none was opened");
        return on_close(None, window, cx);
    };
    let menu = menu.0.clone();
    menu.open(place, lines, Box::new(on_close), window, cx);
}
