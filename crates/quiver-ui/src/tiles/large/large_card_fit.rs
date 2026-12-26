use super::large_card::{
    ACTIONS_ABOVE, DESCRIPTION_LINE, DESCRIPTION_LINES, SOURCE_LINE, TITLE_LINE,
};
use super::share::Share;

const GAPS_BETWEEN_WORDS: f32 = 4.0;
const STACKED_UNTIL: f32 = 760.0;
const TIGHT_UNTIL: f32 = 900.0;
const BANNER_SHARE: f32 = 0.56;
const WIDEST_BANNER: f32 = 720.0;
const DOWNLOAD_GAP: f32 = 6.0;
const DOWNLOAD_PADDING_Y: f32 = 16.0;
const DESCRIPTION: f32 = 14.5;
const CONTROL_HEIGHT: f32 = 44.0;
const TIGHT_PADDING_X: f32 = 20.0;
const TIGHT_PADDING_Y: f32 = 12.0;
const TIGHT_GAP: f32 = 4.0;
const TIGHT_DESCRIPTION: f32 = 13.0;
const TIGHT_CONTROL_HEIGHT: f32 = 34.0;

const HEADER_PADDING_X: f32 = 26.0;
const HEADER_PADDING_Y: f32 = 14.0;
const HEADER_GAP: f32 = 6.0;
const HEADER_TITLE: f32 = 36.0;
const HEADER_CONTROL_HEIGHT: f32 = 28.0;

const PAGE_TITLE: Share = Share {
    of_width: 0.04,
    least: 26.0,
    most: 52.0,
};
const PAGE_GAP: Share = Share {
    of_width: 0.01,
    least: 5.0,
    most: 10.0,
};
const PAGE_PADDING_Y: Share = Share {
    of_width: 0.026,
    least: 16.0,
    most: 28.0,
};
const PADDING_X: Share = Share {
    of_width: 0.034,
    least: 22.0,
    most: 34.0,
};
const DOWNLOAD_TITLE: Share = Share {
    of_width: 0.032,
    least: 24.0,
    most: 36.0,
};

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
        let (title, gap) = (PAGE_TITLE.of(width), PAGE_GAP.of(width));
        let padding_y = PAGE_PADDING_Y.of(width);
        if !is_tight(width) {
            return Self::at(width, title, gap, padding_y);
        }
        Self::at(width, title, TIGHT_GAP, padding_y.min(TIGHT_PADDING_Y))
    }

    pub fn download(width: f32) -> Self {
        let title = DOWNLOAD_TITLE.of(width);
        Self::at(width, title, DOWNLOAD_GAP, DOWNLOAD_PADDING_Y)
    }

    pub(crate) fn header(banner_width: f32) -> Self {
        Self {
            is_stacked: false,
            banner_width,
            padding_x: HEADER_PADDING_X,
            padding_y: HEADER_PADDING_Y,
            gap: HEADER_GAP,
            title: HEADER_TITLE,
            description: TIGHT_DESCRIPTION,
            control_height: HEADER_CONTROL_HEIGHT,
        }
    }

    pub fn banner_height(&self) -> f32 {
        self.banner_width / 2.0
    }

    pub fn height(&self) -> f32 {
        match self.is_stacked {
            true => self.banner_height() + self.words_height(),
            false => self.banner_height().max(self.words_height()),
        }
    }

    fn words_height(&self) -> f32 {
        let title = TITLE_LINE * self.title;
        let description = DESCRIPTION_LINE * self.description * DESCRIPTION_LINES as f32;
        let actions = ACTIONS_ABOVE + self.control_height;
        let around = 2.0 * self.padding_y + GAPS_BETWEEN_WORDS * self.gap;
        around + SOURCE_LINE + title + description + actions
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
            false => (width * BANNER_SHARE).min(WIDEST_BANNER).round(),
        };
        let roomy = Self {
            is_stacked,
            banner_width,
            padding_x: PADDING_X.of(width),
            padding_y,
            gap,
            title,
            description: DESCRIPTION,
            control_height: CONTROL_HEIGHT,
        };
        if !is_tight(width) {
            return roomy;
        }
        Self {
            padding_x: TIGHT_PADDING_X,
            description: TIGHT_DESCRIPTION,
            control_height: TIGHT_CONTROL_HEIGHT,
            ..roomy
        }
    }
}

fn is_tight(width: f32) -> bool {
    width > STACKED_UNTIL && width <= TIGHT_UNTIL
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
            (1240.0, false, 694.0, 44.0),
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
    fn a_card_is_as_high_as_its_banner_or_as_both_when_they_are_stacked() {
        for (width, height) in [(1002.0, 280.5), (898.0, 251.5), (618.0, 506.0)] {
            let seen = LargeCardFit::page(width).height();
            assert!((seen - height).abs() < 0.1, "{seen} at {width}");
        }
    }

    #[test]
    fn the_words_grow_with_the_page_between_two_ends() {
        let page = [500.0, 1000.0, 2000.0].map(|width| LargeCardFit::page(width).title);
        assert_eq!(page, [26.0, 40.0, 52.0]);
        let download = [500.0, 1000.0, 2000.0].map(|width| LargeCardFit::download(width).title);
        assert_eq!(download, [24.0, 32.0, 36.0]);
    }

    #[test]
    fn a_download_keeps_its_space_where_a_page_gets_tighter() {
        let space = |fit: LargeCardFit| (fit.padding_y, fit.gap);
        for (width, page) in [
            (760.0, (19.76, 7.6)),
            (800.0, (12.0, 4.0)),
            (1000.0, (26.0, 10.0)),
        ] {
            let (padding, gap) = space(LargeCardFit::page(width));
            assert!((padding - page.0).abs() < 0.01, "at {width}");
            assert!((gap - page.1).abs() < 0.01, "at {width}");
            assert_eq!(space(LargeCardFit::download(width)), (16.0, 6.0));
        }
    }
}
