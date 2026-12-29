use std::cmp::Reverse;

use crate::domain::{ArrowDetail, ArrowEntry, Extends};
use crate::namespace::bare_namespace;

fn is_installed(entry: &ArrowEntry) -> bool {
    entry.state.is_installed()
}

fn versions_of<'a>(
    entries: &'a [ArrowEntry],
    app: &'a str,
) -> impl Iterator<Item = &'a ArrowEntry> {
    entries
        .iter()
        .filter(move |entry| bare_namespace(&entry.namespace) == app)
}

pub fn parent_of<'a>(
    recorded: Option<&'a str>,
    extends: Option<&'a Extends>,
) -> Option<&'a str> {
    recorded.or_else(|| extends.map(|extends| extends.namespace.as_str()))
}

pub fn version_shown<'a>(
    entries: &'a [ArrowEntry],
    app: &'a str,
) -> Option<&'a ArrowEntry> {
    versions_of(entries, app).max_by_key(|entry| {
        (
            is_installed(entry),
            entry.last_used_at.as_deref(),
            Reverse(entry.namespace.as_str()),
        )
    })
}

pub fn has_installed_version(
    entries: &[ArrowEntry],
    app: &str,
) -> bool {
    versions_of(entries, app).any(is_installed)
}

pub(super) fn has_another_version(
    entries: &[ArrowEntry],
    namespace: &str,
) -> bool {
    versions_of(entries, bare_namespace(namespace)).any(|entry| entry.namespace != namespace)
}

pub fn row_of<'a>(
    entries: &'a [ArrowEntry],
    extension: &'a ArrowEntry,
) -> Option<&'a ArrowEntry> {
    let extends = extension.extends.as_ref()?;
    let recorded = extension.parent.as_deref();
    entries
        .iter()
        .find(|entry| Some(entry.namespace.as_str()) == recorded)
        .or_else(|| version_shown(entries, &extends.namespace))
        .filter(|parent| parent.extends.is_none())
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

pub fn dependents_beside_extensions<'a>(
    detail: &'a ArrowDetail,
    entries: &[ArrowEntry],
) -> Vec<&'a str> {
    let extensions = extensions_of(entries, &detail.namespace);
    let is_extension = |dependent: &str| {
        let mut names = extensions.iter().map(|it| bare_namespace(&it.namespace));
        names.any(|name| name == bare_namespace(dependent))
    };
    let dependents = detail.dependents.iter().map(String::as_str);
    dependents.filter(|name| !is_extension(name)).collect()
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
    (!has_installed_version(entries, app)).then(|| app.clone())
}
