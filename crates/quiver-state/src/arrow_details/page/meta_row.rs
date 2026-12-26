use super::{PageInput, ParentLink};
use crate::arrow_details::settings_dialog::settings_sections;
use crate::arrow_details::variable_form::settable;
use crate::domain::{is_inferred, ArrowDetail, QUIVER_DESKTOP_NAMESPACE};
use crate::namespace::bare_namespace;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MetaRow {
    pub is_auto_made: bool,
    pub tags: Vec<String>,
    pub parent: Option<ParentLink>,
    pub has_settings: bool,
    pub variables: usize,
    pub can_inspect: bool,
}

fn counted_variables(detail: &ArrowDetail) -> usize {
    if bare_namespace(&detail.namespace) == QUIVER_DESKTOP_NAMESPACE {
        return 0;
    }
    settable(detail).count()
}

impl MetaRow {
    pub fn of(input: &PageInput<'_>) -> Self {
        let detail = input.detail;
        Self {
            is_auto_made: is_inferred(detail.origin),
            tags: detail.tags.clone(),
            parent: ParentLink::of(detail, input.entries),
            has_settings: !settings_sections(detail, input.entries).is_empty(),
            variables: counted_variables(detail),
            can_inspect: !detail.targets.is_empty(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::first_launch::FirstLaunch;
    use crate::i18n::Translator;

    #[test]
    fn every_arrow_but_quiver_says_how_many_variables_it_has() {
        let quiver = FirstLaunch::Waiting.detail(&Translator::default());
        for (namespace, expected) in [
            (QUIVER_DESKTOP_NAMESPACE.to_owned(), 0),
            (format!("{QUIVER_DESKTOP_NAMESPACE}@stable-1"), 0),
            ("github.com/a/b".to_owned(), 4),
        ] {
            let detail = ArrowDetail {
                namespace: namespace.clone(),
                ..quiver.clone()
            };
            assert_eq!(counted_variables(&detail), expected, "{namespace}");
        }
    }
}
