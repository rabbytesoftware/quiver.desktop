use crate::domain::{ArrowEntry, Home};

#[derive(Clone, Copy, Default)]
pub struct RecommendedInput<'a> {
    pub home: Option<&'a Home>,
    pub has_failed: bool,
    pub library: &'a [ArrowEntry],
    pub category: Option<&'a str>,
    pub only_for: Option<&'a str>,
}
