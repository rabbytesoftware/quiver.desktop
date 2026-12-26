use gpui::{App, Window};

use crate::{MenuLine, MenuPlace, PickFn, SystemMenu};

pub(super) struct StepsThrough;

impl SystemMenu for StepsThrough {
    fn open(
        &self,
        _: MenuPlace,
        lines: Vec<MenuLine>,
        on_pick: PickFn,
        window: &mut Window,
        cx: &mut App,
    ) {
        let current = lines
            .iter()
            .position(|line| matches!(line, MenuLine::Checked(_)));
        let next = current.map_or(0, |index| (index + 1) % lines.len());
        on_pick(Some(next), window, cx);
    }
}
