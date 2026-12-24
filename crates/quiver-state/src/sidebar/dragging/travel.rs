const LIFTS_AFTER: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Travel {
    pub right: f32,
    pub down: f32,
}

impl Travel {
    pub fn lifts(self) -> bool {
        self.right.hypot(self.down) >= LIFTS_AFTER
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_is_lifted_after_eight_points_in_any_direction() {
        for (right, down, expected) in [
            (0.0, 7.9, false),
            (0.0, -8.0, true),
            (6.0, 6.0, true),
            (5.0, 5.0, false),
        ] {
            assert_eq!(Travel { right, down }.lifts(), expected, "{right} {down}");
        }
    }
}
