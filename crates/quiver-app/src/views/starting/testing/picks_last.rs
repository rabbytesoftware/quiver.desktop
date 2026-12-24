use gpui::{App, Window};
use quiver_ui::{MenuLine, PickFn, SystemMenu};

pub struct PicksTheLast;

impl SystemMenu for PicksTheLast {
    fn open(
        &self,
        lines: Vec<MenuLine>,
        on_pick: PickFn,
        window: &mut Window,
        cx: &mut App,
    ) {
        on_pick(lines.len() - 1, window, cx);
    }
}
