use std::time::Duration;

use crate::spinners::dot_grid::{Dots, DIM};

pub(crate) const BANG: [u8; 5] = [0b00100, 0b00100, 0b00100, 0b00000, 0b00100];
pub(crate) const ARROW_UP: [u8; 5] = [0b00100, 0b01110, 0b10101, 0b00100, 0b00100];
pub(crate) const ARROW_DOWN: [u8; 5] = [0b00100, 0b00100, 0b10101, 0b01110, 0b00100];
const RUN_PERIOD: Duration = Duration::from_millis(1400);
const FIRST_DELAY: f32 = 0.30;
const DELAY_STEP: f32 = 0.15;
const CENTRE: std::ops::RangeInclusive<usize> = 1..=3;
const EASE: [f32; 2] = [0.42, 0.58];
const HALVINGS: usize = 24;

pub(crate) fn running_dots(elapsed: Duration) -> Dots {
    let elapsed = into_period(elapsed).as_secs_f32();
    std::array::from_fn(|row| std::array::from_fn(|column| running_dot(row, column, elapsed)))
}

fn into_period(elapsed: Duration) -> Duration {
    let into = elapsed.as_nanos() % RUN_PERIOD.as_nanos();
    Duration::from_nanos(u64::try_from(into).unwrap_or_default())
}

fn running_dot(
    row: usize,
    column: usize,
    elapsed: f32,
) -> f32 {
    if !CENTRE.contains(&row) || !CENTRE.contains(&column) {
        return DIM;
    }
    let steps = (row + column - 2) as f32;
    blink(elapsed - FIRST_DELAY - DELAY_STEP * steps)
}

fn blink(elapsed: f32) -> f32 {
    let period = RUN_PERIOD.as_secs_f32();
    let progress = elapsed.rem_euclid(period) / period * 2.0;
    if progress < 1.0 {
        return 1.0 - ease_in_out(progress);
    }
    ease_in_out(progress - 1.0)
}

fn ease_in_out(progress: f32) -> f32 {
    let around = (0..HALVINGS).fold([0.0, 1.0], |range, _| halved(range, progress));
    bezier(around[0].midpoint(around[1]), [0.0, 1.0])
}

fn halved(
    [low, high]: [f32; 2],
    progress: f32,
) -> [f32; 2] {
    let middle = low.midpoint(high);
    if bezier(middle, EASE) < progress {
        return [middle, high];
    }
    [low, middle]
}

fn bezier(
    time: f32,
    [first, second]: [f32; 2],
) -> f32 {
    let left = 1.0 - time;
    3.0 * left.powi(2) * time * first + 3.0 * left * time.powi(2) * second + time.powi(3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spinners::dot_grid::dots_from_bits;

    #[test]
    fn running_keeps_the_ring_dim_and_the_centre_lit() {
        let dots = running_dots(Duration::from_secs_f32(FIRST_DELAY));
        assert_eq!(dots[0][0], DIM);
        assert_eq!(dots[4][2], DIM);
        assert!(
            dots[1][1] > 0.99,
            "a dot is solid when its own blink starts"
        );
    }

    #[test]
    fn dots_blink_along_the_diagonal() {
        let dots = running_dots(Duration::from_secs_f32(FIRST_DELAY) + RUN_PERIOD / 4);
        assert!(
            dots[1][1] < dots[3][3],
            "the first dot is further into its blink than the last"
        );
    }

    #[test]
    fn the_blinks_come_again_every_period_however_long_it_runs() {
        const PERIODS_IN_A_MONTH: u32 = 1_851_428;
        let begun = Duration::from_millis(90);
        let later = begun + RUN_PERIOD * PERIODS_IN_A_MONTH;
        assert_eq!(running_dots(later), running_dots(begun));
    }

    #[test]
    fn bang_and_arrow_match_the_boards() {
        let bang = dots_from_bits(&BANG);
        assert_eq!(bang[3][2], DIM);
        assert_eq!(bang[4][2], 1.0);
        let arrow = dots_from_bits(&ARROW_UP);
        assert_eq!((arrow[2][0], arrow[2][4], arrow[1][1]), (1.0, 1.0, 1.0));
        let mut mirrored = ARROW_UP;
        mirrored.reverse();
        assert_eq!(ARROW_DOWN, mirrored);
    }
}
