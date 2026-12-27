use crate::console::frames::parse_rfc3339_ms;
use crate::domain::{ArrowDetail, Usage};
use crate::downloads::size_text;
use crate::i18n::en::arrow_page::arrow_settings as keys;
use crate::i18n::format::{format_date_here, format_number};
use crate::i18n::Key;

const SHORT_COMMIT: usize = 7;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfoLine {
    pub label: Key,
    pub value: String,
}

fn day(
    stamp: Option<&String>,
    offset_ms: fn(i64) -> i64,
) -> Option<String> {
    let at = parse_rfc3339_ms(stamp?)?;
    Some(format_date_here(at, offset_ms))
}

impl InfoLine {
    pub fn all_of(
        detail: &ArrowDetail,
        usage: Option<&Usage>,
        offset_ms: fn(i64) -> i64,
    ) -> Vec<Self> {
        let usage = usage.filter(|usage| usage.bytes > 0 || usage.files > 0);
        let commit: String = detail.installed_commit.chars().take(SHORT_COMMIT).collect();
        [
            (
                keys::INSTALLED,
                day(detail.installed_at.as_ref(), offset_ms),
            ),
            (
                keys::LAST_USED,
                day(detail.last_used_at.as_ref(), offset_ms),
            ),
            (keys::SIZE, usage.map(|usage| size_text(usage.bytes))),
            (
                keys::FILES,
                usage.map(|usage| format_number(usage.files as f64)),
            ),
            (keys::COMMIT, Some(commit).filter(|text| !text.is_empty())),
        ]
        .into_iter()
        .filter_map(|(label, value)| {
            Some(Self {
                label,
                value: value?,
            })
        })
        .collect()
    }
}
