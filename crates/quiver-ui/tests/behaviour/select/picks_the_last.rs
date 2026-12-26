use gpui::{App, Window};
use quiver_ui::{MenuLine, MenuPlace, PickFn, SystemMenu};

use super::Shown;

pub(super) struct PicksTheLast(pub(super) Shown);

impl SystemMenu for PicksTheLast {
    fn open(
        &self,
        place: MenuPlace,
        lines: Vec<MenuLine>,
        on_pick: PickFn,
        window: &mut Window,
        cx: &mut App,
    ) {
        let last = lines.len() - 1;
        self.0.borrow_mut().push((place, lines));
        on_pick(Some(last), window, cx);
    }
}
