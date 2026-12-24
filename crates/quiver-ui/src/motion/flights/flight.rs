use std::cell::RefCell;
use std::rc::Rc;

use gpui::{AnyElement, App, Bounds, Pixels, SharedString, Window};

use crate::motion::flights::aloft::Aloft;
use crate::motion::flights::art_look::ArtLook;
use crate::motion::flights::flight_state::FlightState;
use crate::motion::flights::landing::Landing;
use crate::motion::flights::perch::Perch;
use crate::motion::flights::trip::Trip;

#[derive(Clone, Default)]
pub struct Flight(Rc<RefCell<FlightState>>);

impl Flight {
    pub fn place_of(
        &self,
        name: &str,
    ) -> Option<Bounds<Pixels>> {
        self.0.borrow().place_of(name)
    }

    pub fn is_under_way(&self) -> bool {
        self.0.borrow().is_under_way()
    }

    pub fn take_off(
        &self,
        trip: Trip,
    ) {
        self.0.borrow_mut().take_off(trip);
    }

    pub fn end(&self) {
        self.0.borrow_mut().end();
    }

    pub fn begin_frame(
        &self,
        window: &Window,
        cx: &App,
    ) {
        let now = cx.background_executor().now();
        self.0.borrow_mut().begin_frame(now, window.viewport_size());
        if self.is_under_way() {
            window.request_animation_frame();
        }
    }

    pub fn perch(
        &self,
        name: impl Into<SharedString>,
        place: impl Into<SharedString>,
        look: ArtLook,
    ) -> Perch {
        Perch {
            flight: self.clone(),
            name: name.into(),
            place: place.into(),
            look,
        }
    }

    pub(super) fn stand(
        &self,
        perch: &Perch,
        landing: Landing,
    ) {
        self.0.borrow_mut().stand(perch, landing);
    }

    pub(super) fn is_awaited_at(
        &self,
        name: &str,
        bounds: Bounds<Pixels>,
    ) -> bool {
        self.0.borrow().is_awaited_at(name, bounds)
    }

    pub(super) fn lay_over(
        &self,
        overlay: Option<AnyElement>,
    ) {
        self.0.borrow_mut().overlay = overlay;
    }

    pub(super) fn take_overlay(&self) -> Option<AnyElement> {
        self.0.borrow_mut().overlay.take()
    }

    pub(super) fn aloft(&self) -> Option<Aloft> {
        self.0.borrow().aloft()
    }
}
