const MS_IN_SECOND: i64 = 1000;
const SECONDS_IN_MINUTE: i64 = 60;
const SECONDS_IN_HOUR: i64 = 3600;
const SECONDS_IN_DAY: i64 = 86_400;
const DAYS_FROM_MARCH_OF_YEAR_ZERO: i64 = 719_468;
const DAYS_IN_ERA: i64 = 146_097;
const YEARS_IN_ERA: i64 = 400;
const YEARS_IN_CENTURY: i64 = 100;
const YEARS_TO_LEAP: i64 = 4;
const DAYS_IN_FOUR_YEARS: i64 = 1460;
const DAYS_IN_CENTURY: i64 = 36_524;
const DAYS_IN_YEAR: i64 = 365;
const MONTHS_IN_YEAR: i64 = 12;
const JANUARY_AND_FEBRUARY: i64 = 2;
const DAYS_IN_FIVE_MONTHS: i64 = 153;
const FIVE_MONTHS: i64 = 5;
const TO_ROUND: i64 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CivilTime {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
}

impl CivilTime {
    pub fn of_epoch_ms(ms: i64) -> Self {
        let seconds = ms.div_euclid(MS_IN_SECOND);
        let (year, month, day) = date(seconds.div_euclid(SECONDS_IN_DAY));
        let of_day = seconds.rem_euclid(SECONDS_IN_DAY);
        Self {
            year,
            month,
            day,
            hour: of_day / SECONDS_IN_HOUR,
            minute: of_day % SECONDS_IN_HOUR / SECONDS_IN_MINUTE,
            second: of_day % SECONDS_IN_MINUTE,
        }
    }
}

fn date(days_since_epoch: i64) -> (i64, i64, i64) {
    let days = days_since_epoch + DAYS_FROM_MARCH_OF_YEAR_ZERO;
    let era = days.div_euclid(DAYS_IN_ERA);
    let day_of_era = days.rem_euclid(DAYS_IN_ERA);
    let year_of_era = (day_of_era - day_of_era / DAYS_IN_FOUR_YEARS + day_of_era / DAYS_IN_CENTURY
        - day_of_era / (DAYS_IN_ERA - 1))
        / DAYS_IN_YEAR;
    let day_of_year = day_of_era
        - (DAYS_IN_YEAR * year_of_era + year_of_era / YEARS_TO_LEAP
            - year_of_era / YEARS_IN_CENTURY);
    let month_from_march = (FIVE_MONTHS * day_of_year + TO_ROUND) / DAYS_IN_FIVE_MONTHS;
    let day = day_of_year - (DAYS_IN_FIVE_MONTHS * month_from_march + TO_ROUND) / FIVE_MONTHS + 1;
    let month = (month_from_march + JANUARY_AND_FEBRUARY) % MONTHS_IN_YEAR + 1;
    let year = year_of_era + era * YEARS_IN_ERA + i64::from(month <= JANUARY_AND_FEBRUARY);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_counts_from_the_epoch_in_utc() {
        for (ms, (year, month, day), (hour, minute, second)) in [
            (0, (1970, 1, 1), (0, 0, 0)),
            (-1, (1969, 12, 31), (23, 59, 59)),
            (951_782_399_999, (2000, 2, 28), (23, 59, 59)),
            (951_782_400_000, (2000, 2, 29), (0, 0, 0)),
            (951_868_800_000, (2000, 3, 1), (0, 0, 0)),
            (1_798_103_045_067, (2026, 12, 24), (9, 4, 5)),
            (4_107_542_400_000, (2100, 3, 1), (0, 0, 0)),
        ] {
            let wanted = CivilTime {
                year,
                month,
                day,
                hour,
                minute,
                second,
            };
            assert_eq!(CivilTime::of_epoch_ms(ms), wanted, "{ms}");
        }
    }
}
