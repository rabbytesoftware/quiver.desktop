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
    type PrepaintState = Vec<(AnyElement, ContentMask<Pixels>)>;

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
        let mut drawn = Vec::new();
        for standing in self.flight.passed_over() {
            let Some(overlay) = standing.overlay.take() else {
                continue;
            };
            let Landing { bounds, view, .. } = standing.landing;
            drawn.push(placed(overlay, bounds, view, window, cx));
        }
        let Some(aloft) = self.flight.aloft() else {
            self.flight.end();
            return drawn;
        };
        let picture = div()
            .size_full()
            .child((aloft.draw)(aloft.looks, aloft.share, aloft.bounds.size))
            .children(self.flight.landing_overlay())
            .into_any_element();
        drawn.push(placed(picture, aloft.bounds, aloft.view, window, cx));
        drawn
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
        for (picture, mask) in drawn {
            window.with_content_mask(Some(mask.clone()), |window| picture.paint(window, cx));
        }
    }
}

fn placed(
    mut picture: AnyElement,
    bounds: Bounds<Pixels>,
    view: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, ContentMask<Pixels>) {
    let mask = ContentMask { bounds: view };
    let room = bounds.size.map(AvailableSpace::Definite);
    window.with_content_mask(Some(mask.clone()), |window| {
        picture.prepaint_as_root(bounds.origin, room, window, cx)
    });
    (picture, mask)
}
