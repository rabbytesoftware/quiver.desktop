use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Window,
};

use crate::motion::flights::landing::Landing;
use crate::motion::flights::perch::Perch;

pub(crate) struct Perched {
    pub(super) perch: Perch,
    pub(super) picture: AnyElement,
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
        let view = window.content_mask().bounds;
        let Perch { flight, place } = &self.perch;
        flight.stand(place, Landing { bounds, view });
        self.picture.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.perch.flight.is_awaited_at(&self.perch.place) {
            return;
        }
        self.picture.paint(window, cx);
    }
}
