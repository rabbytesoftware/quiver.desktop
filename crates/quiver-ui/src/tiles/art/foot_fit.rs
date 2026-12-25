use crate::tiles::tile_art::UNDER_THE_MARK;

const BELOW_THE_BADGE: f32 = 34.0;
const BOTTOM: f32 = 13.0;
const TITLE: f32 = 24.0;
const LEAST_TITLE: f32 = 16.0;
const GAP: f32 = 7.0;
const LEAST_GAP: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FootFit {
    pub has_mark: bool,
    pub has_line: bool,
    pub title: f32,
    pub gap: f32,
}

impl FootFit {
    pub(crate) const BOTTOM: f32 = BOTTOM;

    pub fn of(
        height: f32,
        line: f32,
    ) -> Self {
        let beside_the_mark = Self::with_line(true, height - UNDER_THE_MARK - BOTTOM, line);
        let room = height - BELOW_THE_BADGE - BOTTOM;
        beside_the_mark
            .or_else(|| Self::with_line(false, room, line))
            .unwrap_or(Self {
                has_mark: false,
                has_line: false,
                title: room.clamp(0.0, TITLE),
                gap: 0.0,
            })
    }

    pub fn rows_that_fit(
        height: f32,
        row: f32,
        wanted: usize,
    ) -> usize {
        let room = height - UNDER_THE_MARK - BOTTOM - TITLE - LEAST_GAP;
        let fit = (room / row).floor().max(1.0) as usize;
        fit.min(wanted)
    }

    fn with_line(
        has_mark: bool,
        room: f32,
        line: f32,
    ) -> Option<Self> {
        let title = (room - line - LEAST_GAP).min(TITLE);
        let fits = Self {
            has_mark,
            has_line: true,
            title,
            gap: (room - line - title).min(GAP),
        };
        (title >= LEAST_TITLE).then_some(fits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWNER: f32 = 10.0;
    const ADDRESS: f32 = 13.5;

    #[test]
    fn the_gap_gives_way_then_the_title_then_the_icon_then_the_line() {
        for (width, has_mark, has_line, title, gap) in [
            (324.0, true, true, 24.0, 7.0),
            (190.0, true, true, 24.0, 6.0),
            (170.0, true, true, 18.0, 2.0),
            (160.0, false, true, 21.0, 2.0),
            (140.0, false, false, 23.0, 0.0),
            (60.0, false, false, 0.0, 0.0),
        ] {
            let expected = FootFit {
                has_mark,
                has_line,
                title,
                gap,
            };
            assert_eq!(FootFit::of(width / 2.0, OWNER), expected, "{width}");
        }
    }

    #[test]
    fn nothing_lies_over_anything_at_any_width() {
        for width in 0..400 {
            let height = width as f32 / 2.0;
            for line in [OWNER, ADDRESS] {
                let fit = FootFit::of(height, line);
                let said = match fit.has_line {
                    true => fit.gap + line,
                    false => 0.0,
                };
                let top = height - BOTTOM - said - fit.title;
                let above = match fit.has_mark {
                    true => UNDER_THE_MARK,
                    false => BELOW_THE_BADGE,
                };
                assert!(fit.title == 0.0 || top >= above, "{width} {line}: {fit:?}");
            }
        }
    }

    #[test]
    fn an_address_takes_a_second_row_only_beside_a_whole_title() {
        for (width, rows) in [(240.0, 2), (216.0, 2), (210.0, 1), (190.0, 1), (60.0, 1)] {
            let fit = FootFit::rows_that_fit(width / 2.0, ADDRESS, 2);
            assert_eq!(fit, rows, "{width}");
        }
    }
}
