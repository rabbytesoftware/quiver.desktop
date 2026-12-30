use gpui::{
    AnyElement, App, Bounds, Element, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, Position, Style, Window,
};

use crate::surfaces::layers::late::Late;
use crate::surfaces::layers::nesting;

pub(crate) enum LevelEdge {
    Below,
    Above,
}

impl LevelEdge {
    pub(crate) fn around(children: Vec<AnyElement>) -> Vec<AnyElement> {
        let below = std::iter::once(Self::Below.into_any_element());
        let above = std::iter::once(Self::Above.into_any_element());
        below.chain(children).chain(above).collect()
    }
}

impl IntoElement for LevelEdge {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for LevelEdge {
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
        let style = Style {
            position: Position::Absolute,
            ..Style::default()
        };
        (window.request_layout(style, [], cx), ())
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
        if matches!(self, Self::Below) {
            nesting::open_level();
            return Vec::new();
        }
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
        for late in nested {
            late.paint(window, cx);
        }
    }
}
