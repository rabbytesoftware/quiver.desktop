use crate::domain::{ArrowDetail, ArrowEntry, ArrowState};
use crate::namespace::bare_namespace;

pub fn is_installed(state: ArrowState) -> bool {
    !matches!(
        state,
        ArrowState::Absent | ArrowState::Installing | ArrowState::Removed
    )
}

fn versions_of<'a>(
    entries: &'a [ArrowEntry],
    app: &'a str,
) -> impl Iterator<Item = &'a ArrowEntry> {
    entries
        .iter()
        .filter(move |entry| bare_namespace(&entry.namespace) == app)
}

fn last_used<'a>(
    entries: &'a [ArrowEntry],
    app: &'a str,
) -> Option<&'a ArrowEntry> {
    let rank = |entry: &&ArrowEntry| (is_installed(entry.state), entry.last_used_at.clone());
    versions_of(entries, app).max_by_key(rank)
}

fn row_of<'a>(
    entries: &'a [ArrowEntry],
    extension: &'a ArrowEntry,
) -> Option<&'a ArrowEntry> {
    let extends = extension.extends.as_ref()?;
    let recorded = extension.parent.as_deref();
    let parent = entries
        .iter()
        .find(|entry| Some(entry.namespace.as_str()) == recorded);
    parent.or_else(|| last_used(entries, &extends.namespace))
}

pub fn extensions_of(
    entries: &[ArrowEntry],
    app: &str,
) -> Vec<ArrowEntry> {
    let mut extensions: Vec<ArrowEntry> = entries
        .iter()
        .filter(|entry| row_of(entries, entry).is_some_and(|row| row.namespace == app))
        .cloned()
        .collect();
    extensions.sort_by_key(|entry| (entry.name.to_lowercase(), entry.namespace.clone()));
    extensions
}

pub fn is_listed_alone(
    entries: &[ArrowEntry],
    entry: &ArrowEntry,
) -> bool {
    row_of(entries, entry).is_none()
}

pub fn missing_parent(
    entries: &[ArrowEntry],
    detail: &ArrowDetail,
) -> Option<String> {
    let app = &detail.extends.as_ref()?.namespace;
    let has_parent = versions_of(entries, app).any(|entry| is_installed(entry.state));
    (!has_parent).then(|| app.clone())
}
