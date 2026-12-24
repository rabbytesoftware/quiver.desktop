use std::rc::Rc;

use gpui::{App, Global, Window};

use crate::surfaces::menu_line::MenuLine;

pub type PickFn = Box<dyn FnOnce(usize, &mut Window, &mut App)>;

pub trait SystemMenu {
    fn open(
        &self,
        lines: Vec<MenuLine>,
        on_pick: PickFn,
        window: &mut Window,
        cx: &mut App,
    );
}

struct InstalledMenu(Rc<dyn SystemMenu>);

impl Global for InstalledMenu {}

pub fn install_menu(
    cx: &mut App,
    menu: impl SystemMenu + 'static,
) {
    cx.set_global(InstalledMenu(Rc::new(menu)));
}

pub fn open_menu(
    lines: Vec<MenuLine>,
    on_pick: impl FnOnce(usize, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(menu) = cx.try_global::<InstalledMenu>() else {
        log::warn!("no system menu is installed, so none was opened");
        return;
    };
    let menu = menu.0.clone();
    menu.open(lines, Box::new(on_pick), window, cx);
}
