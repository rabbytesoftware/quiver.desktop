use super::DownloadFacts;
use crate::i18n::en::arrow_page::downloads;
use crate::i18n::format::format_percent;
use crate::i18n::{Params, Translator};

const UNIT: f64 = 1000.0;
const SIZE_UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
const FIRST_UNIT_WITH_A_FRACTION: usize = 2;
const MINUTE: u64 = 60;
const LAST_SECOND: u64 = MINUTE - 1;
const HOUR: u64 = 60 * MINUTE;
const LAST_MINUTE: u64 = HOUR - 1;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Amounts {
    pub share: Option<f32>,
    pub percent: Option<String>,
    pub received: String,
    pub total: Option<String>,
    pub rate: Option<String>,
    pub time_left: Option<String>,
}

impl Amounts {
    pub fn short_text(&self) -> String {
        let percent = self.percent.as_ref();
        percent.unwrap_or(&self.received).clone()
    }
}

pub fn size_text(bytes: u64) -> String {
    let mut amount = bytes as f64;
    let mut unit = 0;
    while amount >= UNIT && unit + 1 < SIZE_UNITS.len() {
        amount /= UNIT;
        unit += 1;
    }
    let digits = usize::from(unit >= FIRST_UNIT_WITH_A_FRACTION);
    format!("{amount:.digits$} {}", SIZE_UNITS[unit])
}

pub fn rate_text(
    bytes_per_second: u64,
    tr: &Translator,
) -> String {
    let params = Params::new().with("size", size_text(bytes_per_second));
    tr.t_with(downloads::RATE, &params)
}

fn count(value: u64) -> Params {
    Params::new().with("count", value as f64)
}

pub fn time_left_text(
    seconds: u64,
    tr: &Translator,
) -> String {
    match seconds {
        0..=LAST_SECOND => tr.t_with(downloads::SECONDS_LEFT, &count(seconds)),
        MINUTE..=LAST_MINUTE => {
            tr.t_with(downloads::MINUTES_LEFT, &count(seconds.div_ceil(MINUTE)))
        }
        _ => {
            let params = Params::new()
                .with("hours", (seconds / HOUR) as f64)
                .with("minutes", (seconds % HOUR / MINUTE) as f64);
            tr.t_with(downloads::HOURS_LEFT, &params)
        }
    }
}

pub fn share_of(
    received: u64,
    total: Option<u64>,
) -> Option<f32> {
    let total = total.filter(|total| *total > 0)?;
    Some((received as f64 / total as f64).min(1.0) as f32)
}

pub fn amounts(
    facts: &DownloadFacts,
    tr: &Translator,
) -> Amounts {
    let share = share_of(facts.received, facts.total);
    Amounts {
        share,
        percent: share.map(|share| format_percent(f64::from(share))),
        received: size_text(facts.received),
        total: facts.total.map(size_text),
        rate: facts.rate.map(|rate| rate_text(rate, tr)),
        time_left: facts.seconds_left.map(|eta| time_left_text(eta, tr)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_change_unit_every_thousand() {
        let texts = [
            0,
            999,
            1000,
            412_499,
            47_185_920,
            4_200_000_000,
            7_000_000_000_000_000,
        ]
        .map(size_text);
        assert_eq!(
            texts,
            [
                "0 B",
                "999 B",
                "1 KB",
                "412 KB",
                "47.2 MB",
                "4.2 GB",
                "7000.0 TB"
            ]
        );
    }

    #[test]
    fn time_left_is_seconds_then_minutes_then_hours() {
        let tr = Translator::default();
        let texts = [0, 39, 59, 60, 61, 3599, 3600, 7500].map(|s| time_left_text(s, &tr));
        assert_eq!(
            texts,
            [
                "0 s left",
                "39 s left",
                "59 s left",
                "1 min left",
                "2 min left",
                "60 min left",
                "1 h 0 min left",
                "2 h 5 min left"
            ]
        );
    }

    #[test]
    fn a_download_in_progress_says_everything() {
        let facts = DownloadFacts {
            received: 47_185_920,
            total: Some(176_160_768),
            rate: Some(3_355_443),
            seconds_left: Some(39),
        };
        assert_eq!(
            amounts(&facts, &Translator::default()),
            Amounts {
                share: share_of(47_185_920, Some(176_160_768)),
                percent: Some("27%".into()),
                received: "47.2 MB".into(),
                total: Some("176.2 MB".into()),
                rate: Some("3.4 MB/s".into()),
                time_left: Some("39 s left".into()),
            }
        );
    }

    #[test]
    fn without_a_total_there_are_only_bytes_and_speed() {
        let facts = DownloadFacts {
            received: 5_242_880,
            rate: Some(1_000_000),
            ..DownloadFacts::default()
        };
        assert_eq!(
            amounts(&facts, &Translator::default()),
            Amounts {
                received: "5.2 MB".into(),
                rate: Some("1.0 MB/s".into()),
                ..Amounts::default()
            }
        );
    }

    #[test]
    fn a_share_never_passes_the_whole_and_needs_a_total() {
        let shares = [(5, Some(10)), (15, Some(10)), (5, Some(0)), (5, None)]
            .map(|(received, total)| share_of(received, total));
        assert_eq!(shares, [Some(0.5), Some(1.0), None, None]);
    }
}
