use serde::{Deserialize, Serialize};

use super::arrow::{ArrowOrigin, InferenceConfidence};
use super::extension::{AcceptedType, Extends};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SearchProvenance {
    Installed,
    Dependency,
    Collection,
    Seen,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SearchEntry {
    pub namespace: String,
    pub name: String,
    pub description: String,
    pub tags: Vec<String>,
    pub icon: Option<String>,
    pub banner: Option<String>,
    pub versions: Vec<String>,
    pub compatible_os: Vec<String>,
    pub provenance: Option<SearchProvenance>,
    pub installed: bool,
    pub known: bool,
    pub stars: Option<u64>,
    pub source: Option<String>,
    pub origin: Option<ArrowOrigin>,
    pub confidence: Option<InferenceConfidence>,
    pub host_confidence: Option<InferenceConfidence>,
    pub extends: Option<Extends>,
    pub accepts: Vec<AcceptedType>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveryProvider {
    pub host: String,
    pub ok: bool,
    pub returned: u32,
    pub reason: Option<String>,
    pub retry_after: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoverySummary {
    pub job_id: String,
    pub query: String,
    pub found: u32,
    pub verified: u32,
    pub skipped: u32,
    pub providers: Vec<DiscoveryProvider>,
}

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
