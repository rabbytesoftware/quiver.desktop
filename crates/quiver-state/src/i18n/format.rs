/// `1234.5` -> `1,234.5` (grouping, at most 3 fraction digits like `Intl.NumberFormat`).
pub fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return if value.is_nan() {
            "NaN".into()
        } else if value > 0.0 {
            "∞".into()
        } else {
            "-∞".into()
        };
    }
    let rounded = format!("{:.3}", value.abs());
    let (int_part, frac) = rounded.split_once('.').unwrap_or((&rounded, ""));
    let frac = frac.trim_end_matches('0');
    let grouped = group_thousands(int_part);
    let negative = value < 0.0 && (int_part != "0" || !frac.is_empty());
    let sign = if negative { "-" } else { "" };
    if frac.is_empty() {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped}.{frac}")
    }
}

/// Fixed number of fraction digits (`Intl` `minimumFractionDigits`).
pub fn format_number_fixed(
    value: f64,
    fraction_digits: usize,
) -> String {
    let text = format!("{:.*}", fraction_digits, value.abs());
    let (int_part, frac) = text.split_once('.').unwrap_or((&text, ""));
    let sign = if value < 0.0 { "-" } else { "" };
    if frac.is_empty() {
        format!("{sign}{}", group_thousands(int_part))
    } else {
        format!("{sign}{}.{frac}", group_thousands(int_part))
    }
}

fn group_thousands(digits: &str) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Takes a fraction: `0.4` -> `40%` (and `40` -> `4,000%`, as `Intl` does).
pub fn format_percent(fraction: f64) -> String {
    format!("{}%", format_number((fraction * 100.0).round()))
}

pub fn format_ordinal(place: usize) -> String {
    let suffix = match (place % 100, place % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{place}{suffix}")
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Civil date (UTC) from epoch milliseconds, via Howard Hinnant's days-to-civil algorithm.
fn civil(ms: i64) -> (i64, usize, i64, i64, i64) {
    let secs = ms.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, (month - 1) as usize, day, rem / 3600, rem % 3600 / 60)
}

/// `Mar 5, 2026` (UTC).
pub fn format_date(ms: i64) -> String {
    let (year, month, day, _, _) = civil(ms);
    format!("{} {day}, {year}", MONTHS[month])
}

pub fn format_time(
    ms: i64,
    has_24_hours: bool,
) -> String {
    let (_, _, _, hour, minute) = civil(ms);
    match (has_24_hours, hour) {
        (true, _) => format!("{hour:02}:{minute:02}"),
        (false, 0) => format!("12:{minute:02} AM"),
        (false, 1..=11) => format!("{hour}:{minute:02} AM"),
        (false, 12) => format!("12:{minute:02} PM"),
        (false, _) => format!("{}:{minute:02} PM", hour - 12),
    }
}

pub fn format_month_day_time(ms: i64) -> String {
    let (_, month, day, hour, minute) = civil(ms);
    format!("{:02}-{day:02} {hour:02}:{minute:02}", month + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_moment_is_the_month_the_day_and_the_time() {
        for (ms, expected) in [
            (1_791_122_529_000, "10-04 14:02"),
            (1_767_324_960_000, "01-02 03:36"),
        ] {
            assert_eq!(format_month_day_time(ms), expected);
        }
    }

    #[test]
    fn numbers_use_the_separators_the_reader_expects() {
        assert_eq!(format_number(1234.5), "1,234.5");
        assert_eq!(format_number(1234.0), "1,234");
        assert_eq!(format_number(-1234567.0), "-1,234,567");
        assert_eq!(format_number(0.0), "0");
        assert_eq!(format_number_fixed(0.5, 2), "0.50");
    }

    #[test]
    fn a_place_in_a_row_is_an_ordinal() {
        for (place, said) in [
            (2, "2nd"),
            (3, "3rd"),
            (4, "4th"),
            (12, "12th"),
            (21, "21st"),
        ] {
            assert_eq!(format_ordinal(place), said);
        }
    }

    #[test]
    fn percent_takes_a_fraction_not_a_percentage() {
        assert_eq!(format_percent(0.4), "40%");
        assert_eq!(format_percent(40.0), "4,000%");
    }

    #[test]
    fn dates_render_in_utc_from_any_epoch() {
        let noon = 1_772_721_000_000;
        assert_eq!(format_date(noon), "Mar 5, 2026");
        assert_eq!(format_date(0), "Jan 1, 1970");
    }

    #[test]
    fn a_time_is_written_in_twelve_or_in_twenty_four_hours() {
        for (minutes, twelve, twenty_four) in [
            (0, "12:00 AM", "00:00"),
            (9 * 60 + 5, "9:05 AM", "09:05"),
            (12 * 60, "12:00 PM", "12:00"),
            (13 * 60 + 24, "1:24 PM", "13:24"),
        ] {
            let ms = minutes * 60_000;
            assert_eq!(format_time(ms, false), twelve);
            assert_eq!(format_time(ms, true), twenty_four);
        }
    }
}
