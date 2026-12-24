use super::{PageInput, ParentLink};
use crate::arrow_details::settings_dialog::settings_sections;
use crate::arrow_details::variable_form::settable;
use crate::domain::is_inferred;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MetaRow {
    pub is_auto_made: bool,
    pub tags: Vec<String>,
    pub parent: Option<ParentLink>,
    pub has_settings: bool,
    pub variables: usize,
    pub can_inspect: bool,
}

impl MetaRow {
    pub fn of(input: &PageInput<'_>) -> Self {
        let detail = input.detail;
        Self {
            is_auto_made: is_inferred(detail.origin),
            tags: detail.tags.clone(),
            parent: ParentLink::of(detail, input.entries),
            has_settings: !settings_sections(detail, input.entries).is_empty(),
            variables: settable(detail).count(),
            can_inspect: !detail.targets.is_empty(),
        }
    }
}
