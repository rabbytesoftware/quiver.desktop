use std::ops::RangeInclusive;

const PARTS: RangeInclusive<usize> = 2..=3;
const DIGITS_OF_A_DATE: [usize; 3] = [4, 2, 2];
const YEARS: RangeInclusive<u32> = 2000..=2099;
const MONTHS: RangeInclusive<u32> = 1..=12;
const DAYS: RangeInclusive<u32> = 1..=31;

pub fn is_release_number(text: &str) -> bool {
    is_dotted(text) || is_dated(text)
}

pub fn is_count(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

fn is_dotted(text: &str) -> bool {
    PARTS.contains(&text.split('.').count()) && text.split('.').all(is_count)
}

fn is_dated(text: &str) -> bool {
    match text.split_once('.') {
        Some((date, patch)) => is_date(date) && is_count(patch),
        None => is_date(text),
    }
}

fn is_date(text: &str) -> bool {
    let fields: Vec<&str> = text.split('-').collect();
    let has_a_shape = fields.iter().map(|field| field.len()).eq(DIGITS_OF_A_DATE);
    if !has_a_shape || !fields.iter().all(|field| is_count(field)) {
        return false;
    }
    let is_in = |(field, range): (&str, RangeInclusive<u32>)| {
        field.parse().is_ok_and(|number| range.contains(&number))
    };
    fields.into_iter().zip([YEARS, MONTHS, DAYS]).all(is_in)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_is_numbered_with_dots_or_by_a_real_date() {
        for (text, expected) in [
            ("26.5", true),
            ("26.5.1", true),
            ("2026-10-13", true),
            ("2026-10-13.1", true),
            ("2026-09-27.12", true),
            ("", false),
            ("26", false),
            ("26.5.1.2", false),
            ("26..5", false),
            ("26.x", false),
            ("2026-10", false),
            ("2026-13-01", false),
            ("2026-00-10", false),
            ("2026-10-00", false),
            ("2026-10-32", false),
            ("1999-01-01", false),
            ("9999-99-99", false),
            ("2026-1-13", false),
            ("2026-10-13.", false),
            ("2026-10-13.1.2", false),
            ("2026-10-13.x", false),
            ("2026-10-13-1", false),
            ("2026-10-13-598-g42d87f0", false),
        ] {
            assert_eq!(is_release_number(text), expected, "{text:?}");
        }
    }
}
