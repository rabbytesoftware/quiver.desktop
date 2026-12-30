use std::ops::Range;

use gpui::prelude::*;
use gpui::{
    point, px, relative, size, AnyElement, App, Bounds, ContentMask, Element, ElementId,
    GlobalElementId, InspectorElementId, LayoutId, Pixels, Style, Window,
};

pub(crate) struct Split {
    filled: AnyElement,
    empty: AnyElement,
    reach: Range<f32>,
    step: f32,
}

impl Split {
    pub(crate) fn new(
        filled: impl IntoElement,
        empty: impl IntoElement,
        reach: Range<f32>,
        step: f32,
    ) -> Self {
        Self {
            filled: filled.into_any_element(),
            empty: empty.into_any_element(),
            reach,
            step,
        }
    }
}

fn parts(
    bounds: Bounds<Pixels>,
    reach: &Range<f32>,
    step: f32,
) -> [Bounds<Pixels>; 2] {
    let edge = |fraction: f32| {
        let place = f32::from(bounds.size.width) * fraction.clamp(0.0, 1.0);
        px((place / step).floor() * step)
    };
    let part = |from: Pixels, to: Pixels| {
        let origin = point(bounds.origin.x + from, bounds.origin.y);
        Bounds::new(origin, size(to - from, bounds.size.height))
    };
    let (start, end) = (edge(reach.start), edge(reach.end));
    let empty = match start > px(0.0) {
        true => bounds,
        false => part(end, bounds.size.width),
    };
    [empty, part(start, end)]
}

impl IntoElement for Split {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Split {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let children = [
            self.filled.request_layout(window, cx),
            self.empty.request_layout(window, cx),
        ];
        let style = Style {
            size: size(relative(1.0).into(), relative(1.0).into()),
            ..Style::default()
        };
        (window.request_layout(style, children, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.filled.prepaint(window, cx);
        self.empty.prepaint(window, cx);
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
        let [empty, filled] = parts(bounds, &self.reach, self.step);
        let mut show = |side: &mut AnyElement, bounds: Bounds<Pixels>| {
            let mask = Some(ContentMask { bounds });
            window.with_content_mask(mask, |window| side.paint(window, cx));
        };
        show(&mut self.empty, empty);
        show(&mut self.filled, filled);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(
        left: f32,
        width: f32,
    ) -> Bounds<Pixels> {
        Bounds::new(point(px(left), px(0.0)), size(px(width), px(52.0)))
    }

    #[test]
    fn the_edges_stand_on_whole_steps_inside_the_bar() {
        let whole = area(10.0, 103.0);
        for (reach, expected) in [
            (0.0..0.5, [area(58.0, 55.0), area(10.0, 48.0)]),
            (0.2..0.5, [whole, area(30.0, 28.0)]),
            (0.0..1.01, [area(110.0, 3.0), area(10.0, 100.0)]),
        ] {
            assert_eq!(parts(whole, &reach, 4.0), expected, "{reach:?}");
        }
    }
}
