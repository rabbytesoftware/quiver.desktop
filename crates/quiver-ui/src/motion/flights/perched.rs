use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Div, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, Size, Window,
};

use crate::motion::flights::art_look::ArtLook;
use crate::motion::flights::landing::Landing;
use crate::motion::flights::overlay::Overlay;
use crate::motion::flights::perch::Perch;
use crate::motion::flights::standing::Standing;
use crate::motion::flights::trip::DrawFn;

pub(crate) struct Perched {
    perch: Option<Perch>,
    picture: AnyElement,
    in_flight: DrawFn,
    overlay: Overlay,
}

impl Perched {
    pub fn new<E: IntoElement>(
        picture: impl IntoElement,
        perch: Option<Perch>,
        in_flight: impl Fn([ArtLook; 2], f32, Size<Pixels>) -> E + 'static,
    ) -> Self {
        Self {
            perch,
            picture: picture.into_any_element(),
            in_flight: Rc::new(move |looks, share, size| {
                in_flight(looks, share, size).into_any_element()
            }),
            overlay: Overlay::default(),
        }
    }

    pub fn overlay(
        mut self,
        overlay: Option<Div>,
    ) -> Self {
        self.overlay = Overlay::new(overlay);
        self
    }

    fn standing(
        &self,
        perch: &Perch,
        bounds: Bounds<Pixels>,
        view: Bounds<Pixels>,
    ) -> Standing {
        let look = perch.look;
        Standing {
            name: perch.name.clone(),
            place: perch.place.clone(),
            landing: Landing { bounds, view, look },
            draw: self.in_flight.clone(),
            overlay: self.overlay.clone(),
        }
    }
}

impl IntoElement for Perched {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Perched {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.picture.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.picture.prepaint(window, cx);
        let view = window.content_mask().bounds;
        if let Some(perch) = &self.perch {
            perch.flight.stand(self.standing(perch, bounds, view));
        }
        let perch = self.perch.as_ref();
        if perch.is_some_and(|perch| perch.flight.may_land_at(&perch.place)) {
            return;
        }
        self.overlay.prepaint(bounds, window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let perch = self.perch.as_ref();
        if perch.is_some_and(|perch| perch.flight.is_awaited_at(&perch.name, bounds)) {
            return;
        }
        self.picture.paint(window, cx);
        self.overlay.paint(window, cx);
    }
}
