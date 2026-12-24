use gpui::prelude::*;
use gpui::{
    px, relative, size, AnyElement, App, Bounds, ContentMask, Element, ElementId, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Style, Window,
};

pub(crate) struct Split {
    before: AnyElement,
    after: AnyElement,
    fraction: f32,
    step: f32,
}

impl Split {
    pub(crate) fn new(
        before: impl IntoElement,
        after: impl IntoElement,
        fraction: f32,
        step: f32,
    ) -> Self {
        Self {
            before: before.into_any_element(),
            after: after.into_any_element(),
            fraction,
            step,
        }
    }
}

fn halves(
    bounds: Bounds<Pixels>,
    fraction: f32,
    step: f32,
) -> [Bounds<Pixels>; 2] {
    let reach = f32::from(bounds.size.width) * fraction.clamp(0.0, 1.0);
    let edge = px((reach / step).floor() * step);
    let (mut before, mut after) = (bounds, bounds);
    before.size = size(edge, bounds.size.height);
    after.origin.x += edge;
    after.size.width -= edge;
    [before, after]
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
            self.before.request_layout(window, cx),
            self.after.request_layout(window, cx),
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
        self.before.prepaint(window, cx);
        self.after.prepaint(window, cx);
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
        let shown = halves(bounds, self.fraction, self.step);
        for (side, bounds) in [&mut self.before, &mut self.after].into_iter().zip(shown) {
            let mask = Some(ContentMask { bounds });
            window.with_content_mask(mask, |window| side.paint(window, cx));
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::point;

    use super::*;

    #[test]
    fn the_edge_stands_on_a_whole_step() {
        let area = Bounds::new(point(px(10.0), px(0.0)), size(px(103.0), px(52.0)));
        let [before, after] = halves(area, 0.5, 4.0);
        assert_eq!(before, Bounds::new(area.origin, size(px(48.0), px(52.0))));
        assert_eq!(
            after,
            Bounds::new(point(px(58.0), px(0.0)), size(px(55.0), px(52.0)))
        );
    }

    #[test]
    fn a_spring_past_the_end_stays_inside() {
        let area = Bounds::new(point(px(0.0), px(0.0)), size(px(100.0), px(52.0)));
        assert_eq!(halves(area, 1.01, 4.0)[0], area);
    }
}
