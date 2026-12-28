use gpui::{
    quad, Background, BorderStyle, Bounds, ContentMask, Corners, Edges, Hsla, Pixels, Window,
};

#[derive(Debug, Clone, PartialEq)]
pub(in crate::console) struct ShapePiece {
    pub(super) within: Bounds<Pixels>,
    pub(super) shape: Bounds<Pixels>,
    pub(super) corners: Corners<Pixels>,
}

impl ShapePiece {
    pub(super) fn paint(
        &self,
        colour: impl Into<Background>,
        (line, line_colour): (Pixels, Hsla),
        window: &mut Window,
    ) {
        let edges = Edges {
            top: line,
            ..Edges::default()
        };
        let drawn = quad(
            self.shape,
            self.corners,
            colour,
            edges,
            line_colour,
            BorderStyle::Solid,
        );
        let mask = ContentMask {
            bounds: self.within,
        };
        window.with_content_mask(Some(mask), |window| window.paint_quad(drawn));
    }
}
