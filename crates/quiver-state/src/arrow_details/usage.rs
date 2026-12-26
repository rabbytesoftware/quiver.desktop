use crate::domain::Usage;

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
        assert_eq!(freshest(Some(&stored), None), Some(&stored));
        assert_eq!(freshest(Some(&stored), Some(&fresh)), Some(&fresh));
        assert_eq!(freshest(None, None), None);
    }
}
