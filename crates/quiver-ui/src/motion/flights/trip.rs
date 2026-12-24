use std::rc::Rc;

use gpui::{AnyElement, Pixels, SharedString, Size};

use crate::motion::flights::art_look::ArtLook;
use crate::motion::flights::flight_way::FlightWay;
use crate::motion::flights::place::Place;

pub(super) type DrawFn = Rc<dyn Fn([ArtLook; 2], f32, Size<Pixels>) -> AnyElement>;

pub struct Trip {
    pub(super) from: SharedString,
    pub(super) to: Place,
    pub(super) way: FlightWay,
}

impl Trip {
    pub fn new(
        from: impl Into<SharedString>,
        to: Place,
        way: FlightWay,
    ) -> Self {
        Self {
            from: from.into(),
            to,
            way,
        }
    }
}
