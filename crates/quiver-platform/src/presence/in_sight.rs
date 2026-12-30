#[cfg(any(test, not(windows)))]
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(any(test, not(target_os = "macos")))]
pub(crate) fn one_is_in_sight(hidden: impl IntoIterator<Item = bool>) -> Option<bool> {
    hidden.into_iter().fold(None, |seen, is_hidden| {
        Some(seen.unwrap_or(false) || !is_hidden)
    })
}

#[cfg(any(test, not(windows)))]
pub(crate) fn comes_back(
    is_hidden: &AtomicBool,
    is_seen: bool,
) -> bool {
    is_hidden.swap(!is_seen, Ordering::Relaxed) && is_seen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_window_in_sight_is_enough_and_without_windows_nothing_is_known() {
        for (hidden, wanted) in [
            ([].as_slice(), None),
            (&[true, true], Some(false)),
            (&[true, false], Some(true)),
            (&[false, true], Some(true)),
        ] {
            assert_eq!(one_is_in_sight(hidden.iter().copied()), wanted);
        }
    }

    #[test]
    fn only_what_was_out_of_sight_comes_back() {
        let is_hidden = AtomicBool::default();
        let came_back =
            [true, false, false, true, true].map(|is_seen| comes_back(&is_hidden, is_seen));
        assert_eq!(came_back, [false, false, false, true, false]);
    }
}
