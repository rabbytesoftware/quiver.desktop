//! Column count follows the size of the answer, so a thin answer spends the frame on the art (spec 9.4).

/// Never below this, whatever the answer size or the window. Spec 9.4.
pub const MIN_TILE: u32 = 190;
pub const COLUMN_GAP: u32 = 12;
pub const SEARCH_COLUMNS: usize = 3;

/// Expressed as a cap rather than a per-answer tile width: picking a floor and letting `auto-fill`
/// divide made the outcome depend on the exact grid width (the division lands either side of a whole
/// number, so one floor gave four columns at one window size and two huge tiles at another). This says
/// what is meant: at most `cap` columns, and never a tile below `MIN_TILE`.
pub fn column_cap(total: usize) -> u32 {
    match total {
        0..=3 => 2,
        4..=8 => 4,
        _ => 5,
    }
}

pub fn columns_that_fit(
    wanted: usize,
    available: f32,
) -> usize {
    let (tile, gap) = (MIN_TILE as f32, COLUMN_GAP as f32);
    let fit = ((available + gap) / (tile + gap)).floor() as usize;
    fit.clamp(1, wanted.max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thin_answer_spends_the_frame_on_the_art() {
        assert_eq!(column_cap(1), 2);
        assert_eq!(column_cap(3), 2);
    }

    #[test]
    fn the_cap_opens_up_as_the_answer_grows() {
        assert_eq!(column_cap(4), 4);
        assert_eq!(column_cap(8), 4);
        assert_eq!(column_cap(9), 5);
        assert_eq!(column_cap(100), 5);
    }

    #[test]
    fn a_narrow_page_drops_columns_before_the_tiles_get_too_small() {
        for (available, expected) in [(900., 3), (594., 3), (593., 2), (200., 1), (10., 1)] {
            assert_eq!(
                columns_that_fit(SEARCH_COLUMNS, available),
                expected,
                "{available}"
            );
        }
    }
}
