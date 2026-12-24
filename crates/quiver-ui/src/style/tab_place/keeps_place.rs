use gpui::prelude::*;
use gpui::{canvas, App, ElementId, Window};

use crate::style::focus::FocusableExt;
use crate::style::ids::child_id;
use crate::style::tab_place::TabPlace;

pub trait KeepsPlace: InteractiveElement + ParentElement + Sized {
    fn keeps_place(
        self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let id = child_id(&id.into(), "place");
        let place = window.use_keyed_state(id, cx, TabPlace::new);
        let focus = place.update(cx, |place, _| place.begin_frame());
        let drawn = canvas(
            move |_, window, cx| place.update(cx, |place, cx| place.is_drawn_in(window, cx)),
            |_, (), _, _| {},
        );
        self.track_focus(&focus)
            .no_pointer_focus()
            .child(drawn.absolute())
    }
}

impl<T: InteractiveElement + ParentElement + Sized> KeepsPlace for T {}
