use gpui::FocusHandle;

use crate::keyboard::drawn_control::DrawnControl;
use crate::keyboard::neighbours::Neighbours;

#[derive(Clone)]
pub(crate) struct KeyboardPlace {
    pub control: FocusHandle,
    neighbours: Option<Neighbours>,
}

impl KeyboardPlace {
    pub(crate) fn of(
        control: FocusHandle,
        drawn: &[DrawnControl],
    ) -> Self {
        let index = drawn.iter().position(|other| other.focus == control);
        let neighbours = index.map(|index| Neighbours::of(index, drawn));
        Self {
            control,
            neighbours,
        }
    }

    pub(crate) fn can_be_followed(&self) -> bool {
        self.neighbours.is_some()
    }

    pub(crate) fn has_now(
        &self,
        drawn: &[DrawnControl],
    ) -> Option<FocusHandle> {
        if drawn.iter().any(|other| other.focus == self.control) {
            return Some(self.control.clone());
        }
        self.neighbours.as_ref()?.what_stands_there(drawn)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext, Empty, TestAppContext};

    use super::*;

    fn controls<const N: usize>(cx: &mut TestAppContext) -> [DrawnControl; N] {
        cx.update(|cx| {
            let view = cx.new(|_| Empty).entity_id();
            [(); N].map(|()| DrawnControl {
                focus: cx.focus_handle(),
                view,
            })
        })
    }

    #[gpui::test]
    fn a_control_that_goes_leaves_its_place_to_what_stands_there(cx: &mut TestAppContext) {
        let [add, first, second, last, new] = &controls::<5>(cx);
        let [elsewhere] = &controls::<1>(cx);
        let before = [add, first, second, last, elsewhere].map(Clone::clone);
        let cases: [(&DrawnControl, &[&DrawnControl], Option<&DrawnControl>); 8] = [
            (second, &[add, first, second, last], Some(second)),
            (second, &[add, first, last, elsewhere], Some(last)),
            (second, &[add, last, elsewhere], Some(last)),
            (last, &[add, first, second, elsewhere], Some(second)),
            (last, &[add, elsewhere], Some(add)),
            (first, &[add, new, elsewhere], Some(new)),
            (add, &[new, first, elsewhere], Some(new)),
            (first, &[elsewhere], None),
        ];
        for (index, (gone, now, expected)) in cases.into_iter().enumerate() {
            let now: Vec<DrawnControl> = now.iter().copied().cloned().collect();
            let place = KeyboardPlace::of(gone.focus.clone(), &before);
            let expected = expected.map(|control| control.focus.clone());
            assert_eq!(place.has_now(&now), expected, "case {index}");
        }
    }
}
