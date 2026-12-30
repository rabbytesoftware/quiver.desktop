#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

use chrono::{DateTime, Local, Offset};

use crate::Result;

#[cfg(target_os = "linux")]
use self::linux::time_format;
#[cfg(target_os = "macos")]
use self::macos::time_format;
#[cfg(windows)]
use self::windows::time_format;

const SECOND_MS: i64 = 1000;

#[cfg(target_os = "linux")]
const WHOLE_DAYS: &[&str] = &["%H", "%OH", "%k", "%R", "%T"];
#[cfg(target_os = "macos")]
const WHOLE_DAYS: &[&str] = &["H", "k"];
#[cfg(windows)]
const WHOLE_DAYS: &[&str] = &["H"];

pub fn offset_ms(at_ms: i64) -> i64 {
    let Some(at) = DateTime::from_timestamp_millis(at_ms) else {
        return 0;
    };
    let offset = at.with_timezone(&Local).offset().fix();
    i64::from(offset.local_minus_utc()) * SECOND_MS
}

pub fn has_24_hours() -> Result<bool> {
    time_format().map(|format| counts_whole_days(&format))
}

fn counts_whole_days(format: &str) -> bool {
    WHOLE_DAYS.iter().any(|sign| format.contains(sign))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    const FORMATS: [(&str, bool); 4] = [
        ("%r", false),
        ("%I:%M:%S %p", false),
        ("%H:%M:%S", true),
        ("%T", true),
    ];
    #[cfg(target_os = "macos")]
    const FORMATS: [(&str, bool); 3] = [("h a", false), ("HH", true), ("HH 'Uhr'", true)];
    #[cfg(windows)]
    const FORMATS: [(&str, bool); 3] = [("h:mm tt", false), ("HH:mm", true), ("H 'h' mm", true)];

    #[test]
    fn the_format_of_the_system_says_whether_a_day_is_counted_whole() {
        for (format, is_whole) in FORMATS {
            assert_eq!(counts_whole_days(format), is_whole, "{format}");
        }
    }

    #[test]
    fn the_system_tells_its_time_format() {
        assert!(time_format().is_ok_and(|format| !format.is_empty()));
    }

    #[test]
    fn a_place_is_less_than_a_day_away_from_utc() {
        let offset = offset_ms(1_772_721_000_000);
        assert!(offset.abs() < 24 * 60 * 60 * SECOND_MS, "{offset}");
        assert_eq!(offset_ms(i64::MAX), 0);
    }
}
