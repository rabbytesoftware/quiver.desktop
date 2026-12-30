use crate::shell::{settled_width, SidebarSide};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ResizeDrag {
    pub start_width: f64,
    pub press_x: f64,
    pub side: SidebarSide,
    pub window_width: f64,
}

impl ResizeDrag {
    pub fn width_at(
        &self,
        pointer_x: f64,
    ) -> f64 {
        let grown = (pointer_x - self.press_x) * self.side.growth_sign();
        settled_width(self.start_width + grown, self.window_width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sidebar_follows_the_pointer_from_either_side_and_closes_when_it_is_small() {
        for (side, pointer_x, expected) in [
            (SidebarSide::Left, 620.0, 320.0),
            (SidebarSide::Right, 580.0, 320.0),
            (SidebarSide::Left, 560.0, 260.0),
            (SidebarSide::Left, 500.0, 250.0),
            (SidebarSide::Left, 424.0, 0.0),
            (SidebarSide::Left, 1190.0, 640.0),
        ] {
            let drag = ResizeDrag {
                start_width: 300.0,
                press_x: 600.0,
                side,
                window_width: 1200.0,
            };
            assert_eq!(
                drag.width_at(pointer_x),
                expected,
                "{side:?} at {pointer_x}"
            );
        }
    }
}
