use gpui::{App, Window};

use crate::{MenuLine, MenuPlace, PickFn, SystemMenu};

pub struct FirstLine;

impl SystemMenu for FirstLine {
    fn open(
        &self,
        _: MenuPlace,
        _: Vec<MenuLine>,
        on_close: PickFn,
        window: &mut Window,
        cx: &mut App,
    ) {
        on_close(Some(0), window, cx);
    }
}
