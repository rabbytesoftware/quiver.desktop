use gpui::{
    AnyElement, App, Bounds, Element, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, Refineable, TextStyleRefinement, Window,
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
    type RequestLayoutState = TextStyleRefinement;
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
    ) -> (LayoutId, TextStyleRefinement) {
        let around = window
            .text_style()
            .subtract(&TextStyleRefinement::default());
        (self.child.request_layout(window, cx), around)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        around: &mut TextStyleRefinement,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<Late> {
        nesting::open_level();
        window.with_text_style(Some(around.clone()), |window| {
            self.child.prepaint(window, cx);
        });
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
        around: &mut TextStyleRefinement,
        nested: &mut Vec<Late>,
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_text_style(Some(around.clone()), |window| {
            self.child.paint(window, cx);
        });
        for late in nested {
            late.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::prelude::*;
    use gpui::{canvas, div, px, Context, TestAppContext};

    use crate::surfaces::layers::layer::layer;

    use super::*;

    const LINE: Pixels = px(17.0);

    #[derive(Default)]
    struct Host {
        painted: Vec<Pixels>,
    }

    impl Render for Host {
        fn render(
            &mut self,
            _: &mut Window,
            cx: &mut Context<Self>,
        ) -> impl IntoElement {
            let lines = || {
                let host = cx.entity();
                let paint = move |_, (), window: &mut Window, cx: &mut App| {
                    let line = window.line_height();
                    host.update(cx, |host, _| host.painted.push(line));
                };
                canvas(|_, _, _| (), paint)
            };
            let inside = layer(div().line_height(2.0 * LINE).child(layer(lines())));
            div().line_height(LINE).child(layer(lines())).child(inside)
        }
    }

    #[gpui::test]
    fn a_layer_is_painted_with_the_text_style_around_it(cx: &mut TestAppContext) {
        let (host, cx) = cx.add_window_view(|_, _| Host::default());
        let painted = host.read_with(cx, |host, _| host.painted.clone());
        assert_eq!(painted, [LINE, 2.0 * LINE]);
    }
}
