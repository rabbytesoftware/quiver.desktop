use gpui::{AnyElement, Div, IntoElement, ParentElement, SharedString};

use crate::motion::flights::flight::Flight;
use crate::motion::flights::perched::Perched;

#[derive(Clone)]
pub struct Perch {
    pub(super) flight: Flight,
    pub(super) place: SharedString,
}

impl Perch {
    fn is_awaited(&self) -> bool {
        self.flight.is_awaited_at(&self.place)
    }
}

pub(crate) fn perched(
    picture: impl IntoElement,
    perch: Option<Perch>,
) -> AnyElement {
    let picture = picture.into_any_element();
    match perch {
        Some(perch) => Perched { perch, picture }.into_any_element(),
        None => picture,
    }
}

pub(crate) fn perched_with(
    overlay: Option<Div>,
    picture: Div,
    perch: Option<Perch>,
) -> AnyElement {
    let Some(awaiting) = perch.as_ref().filter(|perch| perch.is_awaited()) else {
        return perched(picture.children(overlay), perch);
    };
    awaiting.flight.lay_over(overlay);
    perched(picture, perch)
}
