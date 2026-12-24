use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Div, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Window,
};

use crate::motion::flights::flight::Flight;
use crate::motion::flights::landing::Landing;
use crate::motion::flights::perch::Perch;

pub(crate) struct Perched {
    perch: Option<Perch>,
    picture: AnyElement,
    overlay: Option<AnyElement>,
}

impl Perched {
    pub fn new(
        picture: impl IntoElement,
        perch: Option<Perch>,
    ) -> Self {
        Self {
            perch,
            picture: picture.into_any_element(),
            overlay: None,
        }
    }

    pub fn overlay(
        mut self,
        overlay: Option<Div>,
    ) -> Self {
        self.overlay = overlay.map(IntoElement::into_any_element);
        self
    }

    fn awaiting(
        &self,
        bounds: Bounds<Pixels>,
    ) -> Option<&Flight> {
        let perch = self.perch.as_ref()?;
        let is_awaited = perch.flight.is_awaited_at(&perch.name, bounds);
        is_awaited.then_some(&perch.flight)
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
        let view = window.content_mask().bounds;
        self.picture.prepaint(window, cx);
        if let Some(perch) = &self.perch {
            let look = perch.look;
            perch.flight.stand(perch, Landing { bounds, view, look });
        }
        if let Some(flight) = self.awaiting(bounds).cloned() {
            return flight.lay_over(self.overlay.take());
        }
        let room = bounds.size.map(AvailableSpace::Definite);
        if let Some(overlay) = &mut self.overlay {
            overlay.prepaint_as_root(bounds.origin, room, window, cx);
        }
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
        if self.awaiting(bounds).is_some() {
            return;
        }
        self.picture.paint(window, cx);
        if let Some(overlay) = &mut self.overlay {
            overlay.paint(window, cx);
        }
    }
}
