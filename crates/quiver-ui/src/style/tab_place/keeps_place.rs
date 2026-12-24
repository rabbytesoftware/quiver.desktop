use gpui::prelude::*;
use gpui::{App, ElementId, Window};

use crate::style::focus::FocusableExt;
use crate::style::ids::child_id;
use crate::style::tab_place::TabPlace;

pub trait KeepsPlace: InteractiveElement + Sized {
    fn keeps_place(
        self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let id = child_id(&id.into(), "place");
        let place = window.use_keyed_state(id, cx, |window, cx| TabPlace::new(window, cx));
        let focus = place.read(cx).focus.clone();
        self.track_focus(&focus).no_pointer_focus()
    }
}

impl<T: InteractiveElement + Sized> KeepsPlace for T {}
