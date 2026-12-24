use std::rc::Rc;

use gpui::{AnyElement, Bounds, IntoElement, Pixels, SharedString, Size};

use crate::motion::flights::flight_way::FlightWay;

pub(super) type DrawFn = Rc<dyn Fn(f32, Size<Pixels>) -> AnyElement>;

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
        draw: impl Fn(f32, Size<Pixels>) -> E + 'static,
    ) -> Self {
        Self {
            from,
            to: to.into(),
            way,
            draw: Rc::new(move |share, size| draw(share, size).into_any_element()),
        }
    }
}
