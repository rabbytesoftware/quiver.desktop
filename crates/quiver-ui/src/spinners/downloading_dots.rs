use std::time::Duration;

use crate::spinners::dot_grid::{dots_from_bits, Dots};
use crate::spinners::dot_mask::SIDE;
use crate::spinners::glyph_dots::ARROW_DOWN;
use crate::spinners::spinner_clock::STEP;

const STEPS_IN_A_ROW: usize = 2;
const STEPS: usize = SIDE * STEPS_IN_A_ROW;

pub(crate) fn downloading_dots(elapsed: Duration) -> Dots {
    let steps = elapsed.as_nanos() / STEP.as_nanos() % STEPS as u128;
    let step = usize::try_from(steps).unwrap_or_default();
    let [from, to] = [step, step + 1].map(|step| fallen_by(step / STEPS_IN_A_ROW));
    std::array::from_fn(|row| {
        std::array::from_fn(|column| from[row][column].midpoint(to[row][column]))
    })
}

fn fallen_by(rows: usize) -> Dots {
    let mut dots = dots_from_bits(&ARROW_DOWN);
    dots.rotate_right(rows % SIDE);
    dots
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spinners::dot_grid::DIM;

    const LIT: f32 = 1.0;
    const HALF: f32 = f32::midpoint(DIM, LIT);

    fn after(steps: usize) -> Dots {
        downloading_dots(STEP * steps as u32)
    }

    #[test]
    fn the_arrow_falls_one_row_in_two_steps_and_comes_in_again_at_the_top() {
        for (steps, expected) in [
            (0, [0b00100, 0b00100, 0b10101, 0b01110, 0b00100]),
            (2, [0b00100, 0b00100, 0b00100, 0b10101, 0b01110]),
            (4, [0b01110, 0b00100, 0b00100, 0b00100, 0b10101]),
            (6, [0b10101, 0b01110, 0b00100, 0b00100, 0b00100]),
            (8, [0b00100, 0b10101, 0b01110, 0b00100, 0b00100]),
        ] {
            assert_eq!(after(steps), dots_from_bits(&expected), "{steps}");
        }
    }

    #[test]
    fn between_two_rows_a_dot_is_half_way() {
        let expected = [
            [DIM, DIM, LIT, DIM, DIM],
            [DIM, DIM, LIT, DIM, DIM],
            [HALF, DIM, LIT, DIM, HALF],
            [HALF, HALF, LIT, HALF, HALF],
            [DIM, HALF, LIT, HALF, DIM],
        ];
        assert_eq!(after(1), expected);
    }

    #[test]
    fn the_last_step_goes_on_into_the_first() {
        assert_eq!(after(STEPS), after(0));
        let last: Vec<f32> = after(STEPS - 1).concat();
        let around = after(STEPS - 2).concat().into_iter().zip(after(0).concat());
        let middle: Vec<f32> = around.map(|(from, to)| from.midpoint(to)).collect();
        assert_eq!(last, middle);
    }
}
