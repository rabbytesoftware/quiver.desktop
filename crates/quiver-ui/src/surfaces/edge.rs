use gpui::prelude::*;
use gpui::{div, px, App, Corners, Div, Hsla, Pixels, Window};

const LINE: f32 = 1.0;
const HAIRLINE: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, IntoElement)]
pub struct Edge {
    line: Hsla,
    corners: Corners<Pixels>,
    width: f32,
    border: f32,
}

impl Edge {
    pub fn around(
        line: Hsla,
        radius: f32,
    ) -> Self {
        Self {
            line,
            corners: Corners::all(px(radius)),
            width: LINE,
            border: 0.0,
        }
    }

    pub(crate) fn hairline(
        line: Hsla,
        radius: f32,
    ) -> Self {
        Self::around(line, radius).width(HAIRLINE)
    }

    pub fn width(
        self,
        width: f32,
    ) -> Self {
        Self { width, ..self }
    }

    pub(crate) fn outside_a_border(
        self,
        border: f32,
    ) -> Self {
        Self { border, ..self }
    }

    fn element(self) -> Div {
        let outside = px(-(self.width + self.border));
        let round = |corner: Pixels| match corner > px(0.0) {
            true => corner + px(self.width),
            false => corner,
        };
        div()
            .debug_selector(|| "edge".into())
            .absolute()
            .top(outside)
            .left(outside)
            .right(outside)
            .bottom(outside)
            .rounded_tl(round(self.corners.top_left))
            .rounded_tr(round(self.corners.top_right))
            .rounded_bl(round(self.corners.bottom_left))
            .rounded_br(round(self.corners.bottom_right))
            .border(px(self.width))
            .border_color(self.line)
    }
}

impl RenderOnce for Edge {
    fn render(
        self,
        _: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        self.element()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{black, point, size, Bounds, Context, TestAppContext};

    use super::*;

    const SIDE: f32 = 100.0;
    const BORDER: f32 = 1.0;

    struct Boxed(Edge);

    impl Render for Boxed {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let inside = div().debug_selector(|| "inside".into()).size_full();
            let boxed = div()
                .relative()
                .m(px(SIDE))
                .size(px(SIDE))
                .border(px(self.0.border))
                .child(self.0)
                .child(inside);
            div().size_full().child(boxed)
        }
    }

    #[gpui::test]
    fn the_line_lies_outside_the_box_and_takes_no_room_in_it(cx: &mut TestAppContext) {
        let edge = Edge::around(black(), 3.0);
        for (edge, outside, border) in [
            (edge, 1.0, 0.0),
            (Edge::hairline(black(), 3.0), 0.5, 0.0),
            (edge.outside_a_border(BORDER), 1.0, BORDER),
        ] {
            let (_, window) = cx.add_window_view(move |_, _| Boxed(edge));
            let square = |start: f32, side: f32| {
                Bounds::new(point(px(start), px(start)), size(px(side), px(side)))
            };
            let line = window.debug_bounds("edge").unwrap();
            assert_eq!(line, square(SIDE - outside, SIDE + 2.0 * outside));
            let inside = window.debug_bounds("inside").unwrap();
            assert_eq!(inside, square(SIDE + border, SIDE - 2.0 * border));
        }
    }
}
