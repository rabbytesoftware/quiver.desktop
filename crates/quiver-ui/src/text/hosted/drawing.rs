use gpui::Pixels;

const GRID: f32 = 256.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Drawing {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

impl Drawing {
    pub(super) fn side_when_drawn(
        &self,
        height: Pixels,
    ) -> Pixels {
        height * (GRID / self.height)
    }

    pub(super) fn width_when_drawn(
        &self,
        height: Pixels,
    ) -> Pixels {
        height * (self.width / self.height)
    }

    pub(super) fn left_in(
        &self,
        side: Pixels,
    ) -> Pixels {
        side * (self.left / GRID)
    }

    pub(super) fn top_in(
        &self,
        side: Pixels,
    ) -> Pixels {
        side * (self.top / GRID)
    }
}

#[cfg(test)]
mod tests {
    use gpui::px;

    use super::*;

    #[test]
    fn a_drawing_gets_its_height_whatever_room_its_grid_leaves_around_it() {
        let drawing = Drawing {
            left: 32.0,
            top: 64.0,
            width: 64.0,
            height: 128.0,
        };
        let side = drawing.side_when_drawn(px(12.0));
        let drawn = [
            side,
            drawing.width_when_drawn(px(12.0)),
            drawing.left_in(side),
            drawing.top_in(side),
        ];
        assert_eq!(drawn, [24.0, 6.0, 3.0, 6.0].map(px));
    }
}
