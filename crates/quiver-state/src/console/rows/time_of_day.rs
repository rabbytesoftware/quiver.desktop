use crate::console::frames::parse_rfc3339_ms;

const DAY_MS: i64 = 86_400_000;
const SECOND_MS: i64 = 1000;
const HOUR: i64 = 3600;
const MINUTE: i64 = 60;

pub(super) fn time_of_day(
    at_ms: i64,
    offset_ms: fn(i64) -> i64,
) -> String {
    let seconds = (at_ms.rem_euclid(DAY_MS) + offset_ms(at_ms)).rem_euclid(DAY_MS) / SECOND_MS;
    let (hours, minutes) = (seconds / HOUR, seconds % HOUR / MINUTE);
    format!("{hours:02}:{minutes:02}:{:02}", seconds % MINUTE)
}

pub(super) fn time_written(
    iso: &str,
    offset_ms: fn(i64) -> i64,
) -> String {
    parse_rfc3339_ms(iso).map_or_else(|| iso.to_owned(), |at| time_of_day(at, offset_ms))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALF_PAST_ONE: i64 = 5_400_000;

    #[test]
    fn a_line_s_time_is_the_viewer_s_and_an_odd_one_is_shown_as_it_came() {
        for (iso, here, further_east) in [
            ("2026-10-04T14:02:14.390123Z", "14:02:14", "15:32:14"),
            ("2026-10-04T23:30:00Z", "23:30:00", "01:00:00"),
            (
                "9223372036854775807-01-01T00:00:00Z",
                "9223372036854775807-01-01T00:00:00Z",
                "9223372036854775807-01-01T00:00:00Z",
            ),
            ("yesterday", "yesterday", "yesterday"),
            ("", "", ""),
        ] {
            assert_eq!(time_written(iso, |_| 0), here);
            assert_eq!(time_written(iso, |_| HALF_PAST_ONE), further_east);
        }
        assert_eq!(time_of_day(-1000, |_| 0), "23:59:59");
    }
}
