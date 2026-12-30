const MINUTE_MS: i64 = 60_000;
const SECOND_MS: i64 = 1000;
const MINUTES_OF_HOUR: i64 = 60;
const MINUTES_OF_DAY: i64 = 1440;
const DAYS_OF_ERA: i64 = 146_097;
const DAYS_BEFORE_EPOCH: i64 = 719_468;

pub fn parse_rfc3339_ms(iso: &str) -> Option<i64> {
    let (date, rest) = iso.split_once(['T', 't', ' '])?;
    let zone_at = rest.find(['Z', 'z', '+', '-']).unwrap_or(rest.len());
    let (clock, zone) = rest.split_at(zone_at);
    let minutes = day_of(date)?
        .checked_mul(MINUTES_OF_DAY)?
        .checked_sub(offset_minutes(zone)?)?;
    minutes
        .checked_mul(MINUTE_MS)?
        .checked_add(clock_ms(clock)?)
}

fn day_of(date: &str) -> Option<i64> {
    let mut parts = date.split('-').map(|part| part.parse::<i64>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    days_since_epoch(year, month, day)
}

fn days_since_epoch(
    year: i64,
    month: i64,
    day: i64,
) -> Option<i64> {
    let (year, months_since_march) = match month {
        1 | 2 => (year - 1, month + 9),
        _ => (year, month - 3),
    };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let day_of_year = (153 * months_since_march + 2) / 5 + day - 1;
    let leap_days = year_of_era / 4 - year_of_era / 100;
    let days_in_era = year_of_era * 365 + leap_days + day_of_year;
    era.checked_mul(DAYS_OF_ERA)?
        .checked_add(days_in_era - DAYS_BEFORE_EPOCH)
}

fn clock_ms(clock: &str) -> Option<i64> {
    let mut parts = clock.split(':');
    let hour: i64 = parts.next()?.parse().ok()?;
    let minute: i64 = parts.next()?.parse().ok()?;
    let (whole, fraction) = split_fraction(parts.next().unwrap_or("0"));
    let second: i64 = whole.parse().ok()?;
    let thousandths: i64 = format!("{fraction:0<3}").get(..3)?.parse().ok()?;
    if hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    Some((hour * MINUTES_OF_HOUR + minute) * MINUTE_MS + second * SECOND_MS + thousandths)
}

fn split_fraction(seconds: &str) -> (&str, &str) {
    seconds.split_once('.').unwrap_or((seconds, ""))
}

fn offset_minutes(zone: &str) -> Option<i64> {
    let (sign, clock) = match zone.split_at_checked(1) {
        None | Some(("Z" | "z", _)) => return Some(0),
        Some(("-", clock)) => (-1, clock),
        Some((_, clock)) => (1, clock),
    };
    let (hours, minutes) = clock.split_once(':').unwrap_or((clock, "0"));
    let hours: i64 = hours.parse().ok()?;
    let minutes: i64 = minutes.parse().ok()?;
    let offset = hours.checked_mul(MINUTES_OF_HOUR)?.checked_add(minutes)?;
    offset.checked_mul(sign)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_is_read_from_its_text_in_whatever_zone_it_was_written() {
        for (text, wanted) in [
            ("1970-01-01T00:00:00Z", Some(0)),
            ("1969-12-31T23:59:59Z", Some(-1000)),
            ("2000-03-01T00:00:00Z", Some(951_868_800_000)),
            ("2000-02-29T00:00:00z", Some(951_782_400_000)),
            ("2026-10-04T14:02:14.390123Z", Some(1_791_122_534_390)),
            ("2026-10-04T14:02:14.5Z", Some(1_791_122_534_500)),
            ("2026-10-04T16:02:14+02:00", Some(1_791_122_534_000)),
            ("2026-10-04 08:32:14-05:30", Some(1_791_122_534_000)),
            ("2026-10-04T14:02:14", Some(1_791_122_534_000)),
            ("2026-10-04T14:02Z", Some(1_791_122_520_000)),
            ("2026-13-01T00:00:00Z", None),
            ("2026-01-32T00:00:00Z", None),
            ("2026-01-01T25:00:00Z", None),
            ("2026-01-01T00:00:00.é1Z", None),
            ("2026-01-01T00:00:00+xZ", None),
            ("9223372036854775807-01-01T00:00:00Z", None),
            ("25252734927766-01-01T00:00:00Z", None),
            ("2026-01-01T00:00:00+9223372036854775807:00", None),
            ("2026-01-01T00:00:00+00:9223372036854775807", None),
            ("yesterday", None),
            ("", None),
        ] {
            assert_eq!(parse_rfc3339_ms(text), wanted, "{text}");
        }
    }
}
