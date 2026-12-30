use std::time::Duration;

use gpui::{Pixels, Size};

use crate::loading::slope::Slope;

const PERIOD: Duration = Duration::from_secs(2);
const BEGUN: f32 = 0.5;
const SCREENS: f32 = 2.0;
const HALF: f32 = 0.5;
const COS_OF_THE_TILT: f32 = 0.866_025_4;
const SIN_OF_THE_TILT: f32 = 0.5;
const TAN_OF_THE_TILT: f32 = SIN_OF_THE_TILT / COS_OF_THE_TILT;
const REACH: f32 = 0.1;
const TILES: [f32; 4] = [-2.0, -1.0, 0.0, 1.0];

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Sheen {
    phase: f32,
    window: Size<Pixels>,
}

impl Sheen {
    pub(super) fn at(
        elapsed: Duration,
        window: Size<Pixels>,
    ) -> Self {
        let turns = elapsed.as_secs_f64() / PERIOD.as_secs_f64();
        Self {
            phase: (turns.fract() as f32 + BEGUN).fract(),
            window,
        }
    }

    pub(super) fn slopes_at(
        self,
        y: Pixels,
    ) -> impl Iterator<Item = Slope> {
        let reach = self.reach();
        TILES.into_iter().flat_map(move |tile| {
            let bright = self.crest(tile, y);
            [bright - reach, bright + reach].map(|clear| Slope { clear, bright })
        })
    }

    fn crest(
        self,
        tile: f32,
        y: Pixels,
    ) -> Pixels {
        let Size { width, height } = self.window;
        width * (SCREENS * (self.phase + tile)) + width - (y - height * HALF) * TAN_OF_THE_TILT
    }

    fn reach(self) -> Pixels {
        let Size { width, height } = self.window;
        let whole = width * (SCREENS * COS_OF_THE_TILT) + height * SIN_OF_THE_TILT;
        whole * (REACH / COS_OF_THE_TILT)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{px, size};

    use super::*;

    const WINDOW: Size<Pixels> = Size {
        width: px(1384.0),
        height: px(844.0),
    };

    fn crests(
        after: Duration,
        y: f32,
    ) -> Vec<f32> {
        let slopes = Sheen::at(after, WINDOW).slopes_at(px(y));
        slopes
            .step_by(2)
            .map(|slope| f32::from(slope.bright))
            .collect()
    }

    fn are_near(
        found: &[f32],
        wanted: &[f32],
    ) -> bool {
        let mut pairs = found.iter().zip(wanted);
        found.len() == wanted.len() && pairs.all(|(found, wanted)| (found - wanted).abs() < 0.1)
    }

    #[test]
    fn the_band_begins_a_second_in_and_crosses_two_windows_in_two_seconds() {
        for (after, wanted) in [
            (Duration::ZERO, [-2768.0, 0.0, 2768.0, 5536.0]),
            (PERIOD / 4, [-2076.0, 692.0, 3460.0, 6228.0]),
            (PERIOD / 2, [-4152.0, -1384.0, 1384.0, 4152.0]),
            (PERIOD, [-2768.0, 0.0, 2768.0, 5536.0]),
        ] {
            let found = crests(after, 422.0);
            assert!(are_near(&found, &wanted), "{after:?}: {found:?}");
        }
    }

    #[test]
    fn the_band_leans_over_and_is_a_tenth_of_its_way_wide() {
        let found = crests(Duration::ZERO, 422.0 + 100.0)[1];
        assert!((found + 57.735).abs() < 0.1, "{found}");
        let reach = Sheen::at(Duration::ZERO, WINDOW).reach();
        assert!((f32::from(reach) - 325.53).abs() < 0.1, "{reach:?}");
        let empty = Sheen::at(Duration::ZERO, size(px(0.0), px(0.0)));
        assert_eq!(empty.reach(), px(0.0));
    }
}
