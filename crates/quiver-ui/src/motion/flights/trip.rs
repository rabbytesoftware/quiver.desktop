use std::rc::Rc;

use gpui::{AnyElement, Bounds, IntoElement, Pixels, SharedString, Size};

use crate::motion::flights::art_look::ArtLook;
use crate::motion::flights::flight_way::FlightWay;

pub(super) type DrawFn = Rc<dyn Fn(ArtLook, f32, Size<Pixels>) -> AnyElement>;

#[derive(Clone)]
pub struct Trip {
    pub(super) from: Bounds<Pixels>,
    pub(super) to: SharedString,
    pub(super) way: FlightWay,
    pub(super) draw: DrawFn,
}

impl Trip {
    pub fn new<E: IntoElement>(
        from: Bounds<Pixels>,
        to: impl Into<SharedString>,
        way: FlightWay,
        draw: impl Fn(ArtLook, f32, Size<Pixels>) -> E + 'static,
    ) -> Self {
        Self {
            from,
            to: to.into(),
            way,
            draw: Rc::new(move |look, share, size| draw(look, share, size).into_any_element()),
        }
    }
}
