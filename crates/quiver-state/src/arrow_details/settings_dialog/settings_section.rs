use crate::arrow_details::variable_form::settable;
use crate::domain::{AcceptedType, ArrowDetail, ArrowEntry};
use crate::extensions::{dependents_beside_extensions, extensions_of};
use crate::i18n::en::arrow_page::arrow_settings as keys;
use crate::i18n::{Key, Translator};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    General,
    Variables,
    Version,
    Extensions,
    Dependencies,
}

fn has_a_version_to_choose(detail: &ArrowDetail) -> bool {
    let is_kept = detail.user_installed;
    let is_behind = detail.state.is_installed() && detail.has_update();
    is_kept || is_behind
}

impl SettingsSection {
    pub const ALL: [Self; 5] = [
        Self::General,
        Self::Variables,
        Self::Version,
        Self::Extensions,
        Self::Dependencies,
    ];

    fn label(self) -> Key {
        match self {
            Self::General => keys::GENERAL,
            Self::Variables => keys::VARIABLES,
            Self::Version => keys::VERSION,
            Self::Extensions => keys::EXTENSIONS,
            Self::Dependencies => keys::DEPENDENCIES,
        }
    }

    pub fn title(
        self,
        accepts: &[AcceptedType],
        tr: &Translator,
    ) -> String {
        match (self, accepts) {
            (Self::Extensions, [only]) if !only.plural.is_empty() => only.plural.clone(),
            _ => tr.t(self.label()),
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Variables => "variables",
            Self::Version => "version",
            Self::Extensions => "extensions",
            Self::Dependencies => "dependencies",
        }
    }

    fn applies_to(
        self,
        detail: &ArrowDetail,
        entries: &[ArrowEntry],
    ) -> bool {
        match self {
            Self::General => detail.user_installed || detail.state.is_installed(),
            Self::Variables => settable(detail).next().is_some(),
            Self::Version => has_a_version_to_choose(detail),
            Self::Extensions => !extensions_of(entries, &detail.namespace).is_empty(),
            Self::Dependencies => {
                let is_needed = !dependents_beside_extensions(detail, entries).is_empty();
                is_needed || !detail.dependencies.is_empty()
            }
        }
    }
}

pub fn settings_sections(
    detail: &ArrowDetail,
    entries: &[ArrowEntry],
) -> Vec<SettingsSection> {
    SettingsSection::ALL
        .into_iter()
        .filter(|section| section.applies_to(detail, entries))
        .collect()
}
