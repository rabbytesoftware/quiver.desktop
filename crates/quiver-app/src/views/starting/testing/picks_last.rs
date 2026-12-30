use gpui::{App, Window};
use quiver_ui::{MenuLine, MenuPlace, PickFn, SystemMenu};

pub struct PicksTheLast;

impl SystemMenu for PicksTheLast {
    fn open(
        &self,
        _: MenuPlace,
        lines: Vec<MenuLine>,
        on_pick: PickFn,
        window: &mut Window,
        cx: &mut App,
    ) {
        on_pick(Some(lines.len() - 1), window, cx);
    }
}
