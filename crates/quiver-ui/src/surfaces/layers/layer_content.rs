use gpui::{
    AnyElement, App, Bounds, Element, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, Window,
};

use crate::surfaces::layers::late::Late;
use crate::surfaces::layers::nesting;

pub(crate) struct LayerContent {
    child: AnyElement,
}

impl LayerContent {
    pub(crate) fn new(child: AnyElement) -> Self {
        Self { child }
    }
}

impl IntoElement for LayerContent {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for LayerContent {
    type RequestLayoutState = ();
    type PrepaintState = Vec<Late>;

    fn id(&self) -> Option<gpui::ElementId> {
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
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<Late> {
        nesting::open_level();
        self.child.prepaint(window, cx);
        let mut nested = nesting::close_level();
        for late in &mut nested {
            late.prepaint(window, cx);
        }
        nested
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        nested: &mut Vec<Late>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
        for late in nested {
            late.paint(window, cx);
        }
    }
}
