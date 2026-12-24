use gpui::{App, ElementId, IntoElement, Window};

use crate::style::ids::child_id;
use crate::style::tab_place::kept::Kept;
use crate::style::tab_place::TabPlace;

pub trait KeepsPlace: IntoElement + Sized {
    fn keeps_place(
        self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> Kept<Self> {
        let id = child_id(&id.into(), "place");
        let place = window.use_keyed_state(id, cx, TabPlace::new);
        place.update(cx, |place, _| place.begin_frame());
        Kept::new(place, self)
    }
}

impl<T: IntoElement + Sized> KeepsPlace for T {}
