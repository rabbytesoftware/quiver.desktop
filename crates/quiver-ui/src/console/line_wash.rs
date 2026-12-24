use gpui::{
    fill, px, size, Bounds, ContentMask, Corners, Hitbox, Hsla, MouseMoveEvent, Pixels, Window,
};

use crate::console::line_colours::LineColours;

pub(super) const EDGE: f32 = 2.0;

pub(super) struct LineWash {
    pub colours: LineColours,
    pub corner: Pixels,
}

#[derive(Debug, Clone, PartialEq)]
struct RoundedRow {
    row: Bounds<Pixels>,
    panel: Bounds<Pixels>,
    corners: Corners<Pixels>,
}

impl RoundedRow {
    fn of(
        row: Bounds<Pixels>,
        panel: Bounds<Pixels>,
        radius: Pixels,
    ) -> Self {
        let reaches_into_the_corner = row.top() < panel.top() + radius;
        let radius = match reaches_into_the_corner {
            true => radius,
            false => px(0.0),
        };
        Self {
            row,
            panel,
            corners: Corners {
                top_left: radius,
                top_right: radius,
                ..Corners::default()
            },
        }
    }

    fn paint(
        &self,
        colour: Hsla,
        window: &mut Window,
    ) {
        let only_the_row = ContentMask { bounds: self.row };
        let panel = fill(self.panel, colour).corner_radii(self.corners);
        window.with_content_mask(Some(only_the_row), |window| window.paint_quad(panel));
    }
}

impl LineWash {
    pub(super) fn paint(
        self,
        row: Bounds<Pixels>,
        pointed_at: &Hitbox,
        window: &mut Window,
    ) {
        let is_hovered = pointed_at.is_hovered(window);
        let wash = match is_hovered {
            true => self.colours.hover,
            false => self.colours.wash,
        };
        let edge = Bounds::new(row.origin, size(px(EDGE), row.size.height));
        let panel = window.content_mask().bounds;
        for (part, colour) in [(row, wash), (edge, self.colours.edge)] {
            RoundedRow::of(part, panel, self.corner).paint(colour, window);
        }
        draw_again_when_the_pointer_comes_or_goes(pointed_at.clone(), is_hovered, window);
    }
}

fn draw_again_when_the_pointer_comes_or_goes(
    row: Hitbox,
    was_hovered: bool,
    window: &mut Window,
) {
    let view = window.current_view();
    window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
        if phase.bubble() && row.is_hovered(window) != was_hovered {
            cx.notify(view);
        }
    });
}

#[cfg(test)]
mod tests {
    use gpui::point;

    use super::*;

    const RADIUS: f32 = 12.0;

    fn row(top: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(10.0), px(top)), size(px(600.0), px(22.0)))
    }

    #[test]
    fn a_wash_follows_the_corner_of_the_panel_as_far_as_its_row_reaches_into_it() {
        let panel = Bounds::new(point(px(10.0), px(100.0)), size(px(600.0), px(300.0)));
        for (top, radius) in [
            (100.0, RADIUS),
            (92.0, RADIUS),
            (106.0, RADIUS),
            (112.0, 0.0),
            (150.0, 0.0),
        ] {
            let wanted = RoundedRow {
                row: row(top),
                panel,
                corners: Corners {
                    top_left: px(radius),
                    top_right: px(radius),
                    ..Corners::default()
                },
            };
            assert_eq!(RoundedRow::of(row(top), panel, px(RADIUS)), wanted, "{top}");
        }
    }
}
