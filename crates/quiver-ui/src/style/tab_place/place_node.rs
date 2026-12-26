use std::panic::Location;

use gpui::prelude::*;
use gpui::{
    div, AnyElement, App, AvailableSpace, Bounds, Element, ElementId, Entity, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Window,
};

use crate::style::tab_place::TabPlace;

pub struct PlaceNode {
    pub place: Entity<TabPlace>,
    pub container: AnyElement,
    pub holder: Option<AnyElement>,
    pub order: isize,
}

impl IntoElement for PlaceNode {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for PlaceNode {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.container.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let place = self.place.read(cx);
        let (around, holder) = (place.around.clone(), place.holder.clone());
        window.set_focus_handle(&around, cx);
        self.place
            .update(cx, |place, cx| place.record_drawing(window, cx));
        let mut holder = div()
            .size_0()
            .track_focus(&holder.tab_index(self.order))
            .into_any_element();
        holder.prepaint_as_root(bounds.origin, AvailableSpace::min_size(), window, cx);
        self.holder = Some(holder);
        self.container.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(holder) = &mut self.holder {
            holder.paint(window, cx);
        }
        self.container.paint(window, cx);
    }
}
