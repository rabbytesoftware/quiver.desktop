use std::cell::RefCell;
use std::rc::Rc;

use gpui::{App, Window};
use quiver_ui::{MenuLine, MenuPlace, PickFn, SystemMenu};

pub struct KeepsTheMenu(pub Rc<RefCell<Vec<MenuLine>>>);

impl SystemMenu for KeepsTheMenu {
    fn open(
        &self,
        _: MenuPlace,
        lines: Vec<MenuLine>,
        _: PickFn,
        _: &mut Window,
        _: &mut App,
    ) {
        self.0.replace(lines);
    }
}
