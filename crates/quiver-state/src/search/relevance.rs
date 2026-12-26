use crate::domain::SearchEntry;

fn is_separator(c: char) -> bool {
    matches!(c, '.' | '-' | '_' | '/') || c.is_whitespace()
}

fn squash(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|c| !is_separator(*c))
        .collect()
}

fn tokens(query: &str) -> Vec<String> {
    query
        .to_lowercase()
        .split(is_separator)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect()
}

pub fn matches_query(
    entry: &SearchEntry,
    query: &str,
) -> bool {
    let words = tokens(query);
    if words.is_empty() {
        return true;
    }
    let mut named = vec![entry.namespace.as_str(), entry.name.as_str()];
    named.extend(entry.tags.iter().map(String::as_str));
    let haystack = squash(&named.join(" "));
    words.iter().all(|word| haystack.contains(word.as_str()))
}

pub fn relevant_local(
    local: &[SearchEntry],
    query: &str,
) -> Vec<SearchEntry> {
    local
        .iter()
        .filter(|e| matches_query(e, query))
        .cloned()
        .collect()
}

#[cfg(test)]
pub(crate) mod fixtures {
    use crate::domain::{SearchEntry, SearchProvenance};

    pub fn entry(
        namespace: &str,
        name: &str,
    ) -> SearchEntry {
        SearchEntry {
            namespace: namespace.into(),
            name: name.into(),
            description: String::new(),
            tags: vec![],
            icon: None,
            banner: None,
            versions: vec![],
            compatible_os: vec![],
            provenance: Some(SearchProvenance::Collection),
            installed: false,
            known: true,
            stars: Some(0),
            source: None,
            origin: None,
            confidence: None,
            ..SearchEntry::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::entry;
    use super::*;

    fn chat() -> SearchEntry {
        entry("github.com/rabbytesoftware/quiver.chat", "Quiver Chat")
    }

    #[test]
    fn finds_quiver_chat_however_the_separators_are_written() {
        for q in [
            "quiver.chat",
            "quiver-chat",
            "quiver_chat",
            "Quiver Chat",
            "quiverchat",
            "quiver/chat",
            " quiver . chat ",
        ] {
            assert!(matches_query(&chat(), q), "{q}");
        }
    }

    #[test]
    fn ignores_separators_on_the_entry_side_too() {
        for (name, q) in [
            ("quiver_chat", "quiver.chat"),
            ("quiver-chat", "quiver_chat"),
            ("Quiver Chat", "quiver-chat"),
        ] {
            assert!(
                matches_query(&entry("github.com/x/other", name), q),
                "{name} / {q}"
            );
        }
    }

    #[test]
    fn does_not_match_on_the_description() {
        let mut other = entry("github.com/rabbytesoftware/quiver.essentials", "Essentials");
        other.description = "Works with Quiver chat too".into();
        assert!(!matches_query(&other, "quiver.chat"));
    }

    #[test]
    fn a_blank_query_matches_everything_and_tags_count() {
        let mut other = entry("github.com/x/y", "Y");
        assert!(matches_query(&other, "  "));
        other.tags = vec!["database".into()];
        assert!(matches_query(&other, "database"));
    }

    #[test]
    fn keeps_only_the_local_entries_the_query_names() {
        let other = entry("github.com/rabbytesoftware/quiver.essentials", "Essentials");
        assert_eq!(relevant_local(&[chat(), other], "quiver.chat"), [chat()]);
    }
}
