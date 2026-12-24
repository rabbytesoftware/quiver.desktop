use std::rc::Rc;

use gpui::{AnyElement, Bounds, IntoElement, Pixels, Size};

use crate::motion::flights::art_look::ArtLook;
use crate::motion::flights::flight_way::FlightWay;

pub(super) type LandsAtFn = Rc<dyn Fn(&str) -> bool>;
pub(super) type DrawFn = Rc<dyn Fn(ArtLook, f32, Size<Pixels>) -> AnyElement>;

#[derive(Clone)]
pub struct Trip {
    pub(super) from: Bounds<Pixels>,
    pub(super) lands_at: LandsAtFn,
    pub(super) way: FlightWay,
    pub(super) draw: DrawFn,
}

impl Trip {
    pub fn new<E: IntoElement>(
        from: Bounds<Pixels>,
        lands_at: impl Fn(&str) -> bool + 'static,
        way: FlightWay,
        draw: impl Fn(ArtLook, f32, Size<Pixels>) -> E + 'static,
    ) -> Self {
        Self {
            from,
            lands_at: Rc::new(lands_at),
            way,
            draw: Rc::new(move |look, share, size| draw(look, share, size).into_any_element()),
        }
    }
}
