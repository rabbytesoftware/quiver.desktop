use super::installed::extensions_of;
use super::{ExtensionGroup, ExtensionRow};
use crate::arrow_details::status::RunState;
use crate::domain::{AcceptedType, ArrowDetail, ArrowEntry};

#[derive(Debug, Clone, PartialEq)]
pub enum ExtensionsSection {
    Nothing,
    Installed(Vec<ExtensionGroup>),
    Search(Vec<ExtensionGroup>),
}

fn group(
    kind: &AcceptedType,
    extensions: &[ArrowEntry],
) -> ExtensionGroup {
    let is_of_kind = |entry: &&ArrowEntry| {
        entry
            .extends
            .as_ref()
            .is_some_and(|extends| extends.extension_type == kind.key)
    };
    ExtensionGroup {
        kind: kind.clone(),
        rows: extensions
            .iter()
            .filter(is_of_kind)
            .cloned()
            .map(ExtensionRow::of)
            .collect(),
    }
}

pub fn extensions_section(
    detail: &ArrowDetail,
    entries: &[ArrowEntry],
) -> ExtensionsSection {
    if detail.accepts.is_empty() {
        return ExtensionsSection::Nothing;
    }
    let extensions = extensions_of(entries, &detail.namespace);
    let groups = detail
        .accepts
        .iter()
        .map(|kind| group(kind, &extensions))
        .collect();
    match RunState::from(detail.state).is_installed() {
        true => ExtensionsSection::Installed(groups),
        false => ExtensionsSection::Search(groups),
    }
}
