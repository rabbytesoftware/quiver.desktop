const NARROWEST_CARD: f32 = 190.0;
const GAP: f32 = 14.0;

pub fn columns_that_fit(
    wanted: usize,
    available: f32,
) -> usize {
    let fit = ((available + GAP) / (NARROWEST_CARD + GAP)).floor() as usize;
    fit.clamp(1, wanted.max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrow_page_drops_columns_before_the_cards_get_too_small() {
        for (wanted, available, expected) in [
            (3, 1152.0, 3),
            (3, 598.0, 3),
            (3, 597.0, 2),
            (4, 1152.0, 4),
            (4, 801.0, 3),
            (4, 200.0, 1),
            (4, 10.0, 1),
        ] {
            assert_eq!(
                columns_that_fit(wanted, available),
                expected,
                "{wanted} in {available}"
            );
        }
    }
}
