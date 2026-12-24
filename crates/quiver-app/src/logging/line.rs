use std::time::{SystemTime, UNIX_EPOCH};

use log::Level;
use quiver_state::i18n::CivilTime;

use super::cleaning::clean;

pub(super) fn of(
    at: SystemTime,
    level: Level,
    target: &str,
    text: &str,
) -> String {
    format!("{} {level} {target}: {}", stamp(at), clean(text))
}

fn stamp(at: SystemTime) -> String {
    let since = at.duration_since(UNIX_EPOCH).unwrap_or_default();
    let time = CivilTime::of_epoch_ms(i64::try_from(since.as_millis()).unwrap_or(i64::MAX));
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        time.year,
        time.month,
        time.day,
        time.hour,
        time.minute,
        time.second,
        since.subsec_millis()
    )
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_line_says_when_how_bad_and_where_and_its_text_is_cleaned() {
        let at = UNIX_EPOCH + Duration::from_millis(1_798_103_045_067);
        assert_eq!(
            of(
                at,
                Level::Warn,
                "quiver_state::remote",
                "https://me:pw@host/x"
            ),
            "2026-12-24T09:04:05.067Z WARN quiver_state::remote: https://[hidden]@host/x"
        );
    }
}
