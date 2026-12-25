use std::f32::consts::PI;

use crate::theme_picker::strength_slider::wave_path::{Curve, WavePath};

const STEPS: usize = 16;
const CAP_STEPS: usize = 10;

type At = [f32; 2];

pub(super) fn outline(
    path: &WavePath,
    half: f32,
) -> Vec<At> {
    let line = flattened(path);
    let turns: Vec<f32> = (0..line.len()).map(|index| turn_at(&line, index)).collect();
    let walked = line.iter().copied().zip(turns.iter().copied());
    let there = walked.clone().map(|(at, turn)| beside(at, turn, half));
    let back = walked
        .clone()
        .rev()
        .map(|(at, turn)| beside(at, turn + PI, half));
    let end = walked.clone().next_back().map(|last| cap(last, half));
    let start = walked
        .clone()
        .next()
        .map(|(at, turn)| cap((at, turn + PI), half));
    there
        .chain(end.into_iter().flatten())
        .chain(back)
        .chain(start.into_iter().flatten())
        .collect()
}

fn flattened(path: &WavePath) -> Vec<At> {
    let mut from = path.start;
    let mut line = vec![from];
    for curve in &path.curves {
        line.extend((1..=STEPS).map(|step| on_curve(from, curve, step as f32 / STEPS as f32)));
        from = curve[2];
    }
    line
}

fn on_curve(
    from: At,
    [first, second, end]: &Curve,
    share: f32,
) -> At {
    let rest = 1.0 - share;
    let [a, b, c, d] = [
        rest * rest * rest,
        3.0 * rest * rest * share,
        3.0 * rest * share * share,
        share * share * share,
    ];
    std::array::from_fn(|axis| a * from[axis] + b * first[axis] + c * second[axis] + d * end[axis])
}

fn turn_at(
    line: &[At],
    index: usize,
) -> f32 {
    let before = line[index.saturating_sub(1)];
    let after = line[(index + 1).min(line.len() - 1)];
    (after[1] - before[1]).atan2(after[0] - before[0])
}

fn beside(
    [x, y]: At,
    turn: f32,
    half: f32,
) -> At {
    [x + turn.sin() * half, y - turn.cos() * half]
}

fn cap(
    (at, turn): (At, f32),
    half: f32,
) -> impl Iterator<Item = At> {
    (1..CAP_STEPS).map(move |step| {
        let share = step as f32 / CAP_STEPS as f32;
        beside(at, turn + share * PI, half)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme_picker::strength_slider::wave_path::{wave, SPAN};

    const HALF: f32 = 4.0;
    const NEAR: f32 = 0.01;

    #[test]
    fn a_flat_wave_is_a_bar_with_round_ends() {
        let outline = outline(&wave(0.0), HALF);
        let reach = |axis: usize| {
            let places = outline.iter().map(|at| at[axis]);
            let least = places.clone().fold(f32::MAX, f32::min);
            (least, places.fold(f32::MIN, f32::max))
        };
        let ((left, right), (top, bottom)) = (reach(0), reach(1));
        assert!((left - (SPAN[0] - HALF)).abs() < NEAR, "{left}");
        assert!((right - (SPAN[1] + HALF)).abs() < NEAR, "{right}");
        assert!((bottom - top - 2.0 * HALF).abs() < NEAR, "{top} {bottom}");
    }

    #[test]
    fn the_outline_of_a_wave_is_as_far_from_it_as_the_stroke_is_wide() {
        let path = wave(1.0);
        let line = flattened(&path);
        for at in outline(&path, HALF) {
            let nearest = line.iter().map(|on| (at[0] - on[0]).hypot(at[1] - on[1]));
            let nearest = nearest.fold(f32::MAX, f32::min);
            assert!(nearest <= HALF + NEAR, "{at:?}: {nearest}");
        }
    }
}
