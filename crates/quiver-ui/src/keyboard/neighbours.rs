use gpui::{EntityId, FocusHandle};

use crate::keyboard::drawn_control::DrawnControl;

#[derive(Clone)]
pub(crate) struct Neighbours {
    view: EntityId,
    before: Vec<FocusHandle>,
}

impl Neighbours {
    pub(crate) fn of(
        index: usize,
        drawn: &[DrawnControl],
    ) -> Self {
        let view = drawn[index].view;
        Self {
            view,
            before: controls_of(view, &drawn[..index]),
        }
    }

    pub(crate) fn what_stands_there(
        &self,
        drawn: &[DrawnControl],
    ) -> Option<FocusHandle> {
        let now = controls_of(self.view, drawn);
        let still_there = |before: &FocusHandle| now.iter().position(|control| control == before);
        let last_before = self.before.iter().rev().find_map(still_there);
        let next = last_before.map_or(0, |index| index + 1);
        now.get(next).or(now.last()).cloned()
    }
}

fn controls_of(
    view: EntityId,
    drawn: &[DrawnControl],
) -> Vec<FocusHandle> {
    let of_the_view = drawn.iter().filter(|control| control.view == view);
    of_the_view.map(|control| control.focus.clone()).collect()
}
