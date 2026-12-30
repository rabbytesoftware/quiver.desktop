use gpui::{App, Window};

use crate::surfaces::menus::menu_line::MenuLine;
use crate::surfaces::menus::menu_place::MenuPlace;

pub type PickFn = Box<dyn FnOnce(Option<usize>, &mut Window, &mut App)>;

pub trait SystemMenu {
    fn open(
        &self,
        place: MenuPlace,
        lines: Vec<MenuLine>,
        on_close: PickFn,
        window: &mut Window,
        cx: &mut App,
    );
}
