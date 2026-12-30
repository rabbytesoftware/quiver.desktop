use gpui::prelude::*;
use gpui::{
    point, px, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId,
    Pixels, SharedString, TextLayout, Window,
};

use crate::text::baseline::{baseline_of, down_to_the_nearest_pixel};

const ANY_LETTER: &str = "x";

pub struct Words(SharedString);

pub fn words(text: impl Into<SharedString>) -> Words {
    Words(text.into())
}

fn baseline_here(window: &Window) -> Pixels {
    let style = window.text_style();
    let size = style.font_size.to_pixels(window.rem_size());
    let line_height = style.line_height.to_pixels(size.into(), window.rem_size());
    let run = style.to_run(ANY_LETTER.len());
    let system = window.text_system();
    baseline_of(
        &system.shape_line(ANY_LETTER.into(), size, &[run], None),
        line_height,
    )
}

impl IntoElement for Words {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Words {
    type RequestLayoutState = (TextLayout, Pixels);
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspected: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let baseline = baseline_here(window);
        let (layout, text) = self.0.request_layout(id, inspected, window, cx);
        (layout, (text, baseline))
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspected: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (text, baseline): &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let down = down_to_the_nearest_pixel(bounds.top() + *baseline, window);
        let lowered = bounds + point(px(0.0), down);
        self.0.prepaint(id, inspected, lowered, text, window, cx);
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspected: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (text, _): &mut Self::RequestLayoutState,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0
            .paint(id, inspected, bounds, text, &mut (), window, cx);
    }
}
