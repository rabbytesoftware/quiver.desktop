mod discovery_provider;
mod discovery_summary;
mod search_entry;
mod search_provenance;

pub use discovery_provider::DiscoveryProvider;
pub use discovery_summary::DiscoverySummary;
pub use search_entry::SearchEntry;
pub use search_provenance::SearchProvenance;

pub fn is_held(entry: &SearchEntry) -> bool {
    entry.installed || entry.provenance == Some(SearchProvenance::Collection)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn entry(
        installed: bool,
        provenance: Option<SearchProvenance>,
    ) -> SearchEntry {
        SearchEntry {
            namespace: "ns".into(),
            name: "n".into(),
            description: String::new(),
            tags: vec![],
            icon: None,
            banner: None,
            versions: vec![],
            compatible_os: vec![],
            provenance,
            installed,
            known: true,
            stars: None,
            source: None,
            origin: None,
            confidence: None,
            ..SearchEntry::default()
        }
    }

    #[test]
    fn held_when_installed_or_from_a_followed_collection() {
        assert!(is_held(&entry(true, Some(SearchProvenance::Seen))));
        assert!(is_held(&entry(false, Some(SearchProvenance::Collection))));
        assert!(!is_held(&entry(false, Some(SearchProvenance::Seen))));
        assert!(!is_held(&entry(false, None)));
    }
}
