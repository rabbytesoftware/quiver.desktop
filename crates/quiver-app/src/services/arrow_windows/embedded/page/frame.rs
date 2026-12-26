use quiver_arrow_host::PageBounds;

const LEAST_EDGE: f64 = 1.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(in super::super) struct PageFrame {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl PageFrame {
    pub fn on_whole_pixels(
        bounds: PageBounds,
        scale: f32,
    ) -> Self {
        let pixel = |edge: f32| (f64::from(edge) * f64::from(scale)).round();
        let (x, y) = (pixel(bounds.x), pixel(bounds.y));
        Self {
            x,
            y,
            width: (pixel(bounds.x + bounds.width) - x).max(LEAST_EDGE),
            height: (pixel(bounds.y + bounds.height) - y).max(LEAST_EDGE),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> PageBounds {
        PageBounds {
            x,
            y,
            width,
            height,
        }
    }

    fn frame(
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    ) -> PageFrame {
        PageFrame {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn every_edge_lands_on_a_pixel_of_the_screen() {
        let cases = [
            (
                bounds(0.0, 46.0, 800.0, 554.0),
                1.0,
                frame(0.0, 46.0, 800.0, 554.0),
            ),
            (
                bounds(10.4, 46.4, 100.2, 50.2),
                1.0,
                frame(10.0, 46.0, 101.0, 51.0),
            ),
            (
                bounds(0.0, 46.0, 801.0, 555.0),
                1.25,
                frame(0.0, 58.0, 1001.0, 693.0),
            ),
            (
                bounds(0.5, 46.5, 10.0, 10.0),
                2.0,
                frame(1.0, 93.0, 20.0, 20.0),
            ),
            (bounds(5.0, 5.0, 0.0, -3.0), 1.0, frame(5.0, 5.0, 1.0, 1.0)),
        ];
        for (given, scale, wanted) in cases {
            assert_eq!(
                PageFrame::on_whole_pixels(given, scale),
                wanted,
                "{given:?} at {scale}"
            );
        }
    }

    #[test]
    fn two_pages_side_by_side_share_their_edge() {
        let left = PageFrame::on_whole_pixels(bounds(0.0, 0.0, 333.3, 100.0), 1.5);
        let right = PageFrame::on_whole_pixels(bounds(333.3, 0.0, 333.3, 100.0), 1.5);
        assert_eq!(left.x + left.width, right.x);
    }
}
