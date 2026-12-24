use gpui::prelude::*;
use gpui::{
    div, AnyElement, App, AvailableSpace, Bounds, ContentMask, Element, ElementId, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Position, Style, Window,
};

use crate::motion::flights::flight::Flight;
use crate::motion::flights::landing::Landing;

pub struct FlightLayer {
    flight: Flight,
}

impl FlightLayer {
    pub fn new(flight: Flight) -> Self {
        Self { flight }
    }
}

impl IntoElement for FlightLayer {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for FlightLayer {
    type RequestLayoutState = ();
    type PrepaintState = Option<(AnyElement, ContentMask<Pixels>)>;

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
        let beside_the_page = Style {
            position: Position::Absolute,
            ..Style::default()
        };
        (window.request_layout(beside_the_page, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.flight.settle();
        for standing in self.flight.passed_over() {
            let Landing { bounds, view, .. } = standing.landing;
            let mask = ContentMask { bounds: view };
            window.with_content_mask(Some(mask), |window| {
                standing.overlay.prepaint(bounds, window, cx);
            });
        }
        let Some(aloft) = self.flight.aloft() else {
            self.flight.end();
            return None;
        };
        let mask = ContentMask { bounds: aloft.view };
        let Bounds { origin, size } = aloft.bounds;
        let room = size.map(AvailableSpace::Definite);
        let mut picture = div()
            .size_full()
            .child((aloft.draw)(aloft.looks, aloft.share, size))
            .children(self.flight.landing_overlay())
            .into_any_element();
        window.with_content_mask(Some(mask.clone()), |window| {
            picture.prepaint_as_root(origin, room, window, cx)
        });
        Some((picture, mask))
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        drawn: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some((picture, mask)) = drawn else {
            return;
        };
        window.with_content_mask(Some(mask.clone()), |window| picture.paint(window, cx));
    }
}
