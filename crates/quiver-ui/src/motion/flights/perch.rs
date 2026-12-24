use gpui::{AnyElement, IntoElement, SharedString};

use crate::motion::flights::flight::Flight;
use crate::motion::flights::perched::Perched;

#[derive(Clone)]
pub struct Perch {
    pub(super) flight: Flight,
    pub(super) place: SharedString,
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
