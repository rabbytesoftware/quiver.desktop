const STACKED_UNTIL: f32 = 760.0;
const TIGHT_UNTIL: f32 = 900.0;
const BANNER_SHARE: f32 = 0.56;
const WIDEST_BANNER: f32 = 720.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LargeCardFit {
    pub is_stacked: bool,
    pub banner_width: f32,
    pub padding_x: f32,
    pub padding_y: f32,
    pub gap: f32,
    pub title: f32,
    pub description: f32,
    pub control_height: f32,
}

impl LargeCardFit {
    pub fn page(width: f32) -> Self {
        let title = (width * 0.04).clamp(26.0, 52.0);
        let gap = (width * 0.01).clamp(5.0, 10.0);
        let padding_y = (width * 0.026).clamp(16.0, 28.0);
        Self::at(width, title, gap, padding_y)
    }

    pub fn download(width: f32) -> Self {
        Self::at(width, (width * 0.032).clamp(24.0, 36.0), 6.0, 16.0)
    }

    pub fn banner_height(&self) -> f32 {
        self.banner_width / 2.0
    }

    fn at(
        width: f32,
        title: f32,
        gap: f32,
        padding_y: f32,
    ) -> Self {
        let is_stacked = width <= STACKED_UNTIL;
        let banner_width = match is_stacked {
            true => width,
            false => (width * BANNER_SHARE).min(WIDEST_BANNER),
        };
        let roomy = Self {
            is_stacked,
            banner_width,
            padding_x: (width * 0.034).clamp(22.0, 34.0),
            padding_y,
            gap,
            title,
            description: 14.5,
            control_height: 44.0,
        };
        if is_stacked || width > TIGHT_UNTIL {
            return roomy;
        }
        Self {
            padding_x: 20.0,
            padding_y: padding_y.min(12.0),
            gap: 4.0,
            description: 13.0,
            control_height: 34.0,
            ..roomy
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_page_puts_the_banner_beside_the_words_and_a_narrow_one_above() {
        let cases = [
            (600.0, true, 600.0, 44.0),
            (760.0, true, 760.0, 44.0),
            (800.0, false, 448.0, 34.0),
            (900.0, false, 504.0, 34.0),
            (1100.0, false, 616.0, 44.0),
            (1240.0, false, 694.4, 44.0),
            (1400.0, false, 720.0, 44.0),
        ];
        for (width, is_stacked, banner, control) in cases {
            for fit in [LargeCardFit::page(width), LargeCardFit::download(width)] {
                let seen = (fit.is_stacked, fit.control_height);
                assert_eq!(seen, (is_stacked, control), "at {width}");
                assert!((fit.banner_width - banner).abs() < 0.01, "at {width}");
                assert!((fit.banner_height() * 2.0 - banner).abs() < 0.01);
            }
        }
    }

    #[test]
    fn the_words_grow_with_the_page_between_two_ends() {
        let page = [500.0, 1000.0, 2000.0].map(|width| LargeCardFit::page(width).title);
        assert_eq!(page, [26.0, 40.0, 52.0]);
        let download = [500.0, 1000.0, 2000.0].map(|width| LargeCardFit::download(width).title);
        assert_eq!(download, [24.0, 32.0, 36.0]);
    }
}
