use std::time::Duration;

use crate::spinners::dot_grid::Dots;
use crate::spinners::dot_mask::{centre, SIDE};
use crate::spinners::markup::attr;

pub(crate) struct Sprite {
    frames: Vec<Dots>,
    pub(crate) step: Duration,
}

impl Sprite {
    pub(crate) fn parse(source: &str) -> Option<Self> {
        let first = source.split("<animate").nth(1)?;
        let count = attr(first, "values")?.split(';').count();
        let seconds: f64 = attr(first, "dur")?.strip_suffix('s')?.parse().ok()?;
        let mut frames = vec![Dots::default(); count];
        for circle in source.split("<circle").skip(1) {
            light(&mut frames, circle)?;
        }
        Some(Self {
            step: whole_millis(seconds) / u32::try_from(count).ok()?,
            frames,
        })
    }

    pub(crate) fn frame_at(
        &self,
        elapsed: Duration,
    ) -> Dots {
        let steps = elapsed.as_nanos() / self.step.as_nanos().max(1);
        let frame = steps % self.frames.len() as u128;
        let frame = usize::try_from(frame).unwrap_or_default();
        self.frames.get(frame).copied().unwrap_or_default()
    }
}

fn whole_millis(seconds: f64) -> Duration {
    let millis = Duration::from_secs_f64(seconds).as_micros().div_ceil(1000);
    Duration::from_millis(u64::try_from(millis).unwrap_or(u64::MAX))
}

fn light(
    frames: &mut [Dots],
    circle: &str,
) -> Option<()> {
    let column = cell(attr(circle, "cx")?)?;
    let row = cell(attr(circle, "cy")?)?;
    let mut opacities = attr(circle, "values")?.split(';');
    for frame in frames {
        frame[row][column] = opacities.next()?.parse().ok()?;
    }
    Some(())
}

fn cell(coordinate: &str) -> Option<usize> {
    let coordinate: usize = coordinate.parse().ok()?;
    (0..SIDE).find(|index| centre(*index) == coordinate)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO_FRAMES: &str = r#"<svg viewBox="0 0 30 30"><circle cx="3" cy="3" r="2" fill-opacity="0.15"><animate attributeName="fill-opacity" values="0.15;1" dur="0.18s"/></circle><circle cx="9" cy="27" r="2" fill-opacity="1"><animate attributeName="fill-opacity" values="1;0.15" dur="0.18s"/></circle></svg>"#;

    fn seen(millis: u64) -> (f32, f32) {
        let sprite = Sprite::parse(TWO_FRAMES).unwrap();
        let dots = sprite.frame_at(Duration::from_millis(millis));
        (dots[0][0], dots[4][1])
    }

    #[test]
    fn frames_step_at_their_edges_and_loop() {
        let (first, second) = ((0.15, 1.0), (1.0, 0.15));
        assert_eq!([seen(0), seen(89)], [first, first]);
        assert_eq!([seen(90), seen(179)], [second, second]);
        assert_eq!(seen(180), first);
    }

    #[test]
    fn the_step_is_the_cycle_shared_by_the_frames() {
        let sprite = Sprite::parse(TWO_FRAMES).unwrap();
        assert_eq!(sprite.step, Duration::from_millis(90));
    }

    #[test]
    fn a_drawing_that_is_no_dot_grid_is_refused() {
        assert!(Sprite::parse("<svg/>").is_none());
        let off_grid = TWO_FRAMES.replace(r#"cx="9""#, r#"cx="10""#);
        assert!(Sprite::parse(&off_grid).is_none());
    }
}
