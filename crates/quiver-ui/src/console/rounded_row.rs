use gpui::{fill, px, Bounds, ContentMask, Corners, Hsla, Pixels, Window};

#[derive(Debug, Clone, PartialEq)]
pub(super) struct RoundedRow {
    row: Bounds<Pixels>,
    panel: Bounds<Pixels>,
    corners: Corners<Pixels>,
}

impl RoundedRow {
    pub(super) fn of(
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

    pub(super) fn paint(
        &self,
        colour: Hsla,
        window: &mut Window,
    ) {
        let only_the_row = ContentMask { bounds: self.row };
        let panel = fill(self.panel, colour).corner_radii(self.corners);
        window.with_content_mask(Some(only_the_row), |window| window.paint_quad(panel));
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, size};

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
