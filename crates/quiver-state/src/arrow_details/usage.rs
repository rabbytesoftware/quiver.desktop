use crate::domain::Usage;
use crate::downloads::size_text;

pub fn usage_text(usage: Option<&Usage>) -> Option<String> {
    usage.map(|usage| size_text(usage.bytes))
}

pub fn freshest<'a>(
    stored: Option<&'a Usage>,
    fresh: Option<&'a Usage>,
) -> Option<&'a Usage> {
    fresh.or(stored)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stored_size_shows_until_the_fresh_one_arrives() {
        let usage = |bytes| Usage {
            bytes,
            ..Usage::default()
        };
        let (stored, fresh) = (usage(412_345_678), usage(1_500_000_000));
        let shown = |fresh| usage_text(freshest(Some(&stored), fresh));
        assert_eq!(shown(None).as_deref(), Some("412.3 MB"));
        assert_eq!(shown(Some(&fresh)).as_deref(), Some("1.5 GB"));
        assert_eq!(usage_text(None), None);
    }
}
