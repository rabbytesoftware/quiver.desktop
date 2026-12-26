use super::{
    settings_sections, DependencyLine, ExtensionLine, InfoLine, Management, SettingsInput,
    SettingsSection,
};
use crate::arrow_details::usage::freshest;
use crate::i18n::Translator;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettingsModel {
    pub sections: Vec<SettingsSection>,
    pub info: Vec<InfoLine>,
    pub management: Vec<Management>,
    pub has_allowed: bool,
    pub extensions: Vec<ExtensionLine>,
    pub used_by: Vec<DependencyLine>,
    pub depends_on: Vec<DependencyLine>,
}

impl SettingsModel {
    pub fn of(
        input: &SettingsInput<'_>,
        tr: &Translator,
    ) -> Self {
        let (detail, entries) = (input.detail, input.entries);
        let job = input.downloads.active_job(&detail.namespace);
        let usage = freshest(detail.usage.as_ref(), input.fresh_usage)
            .filter(|_| detail.state.is_installed());
        let management = match input.is_leaving {
            true => Vec::new(),
            false => Management::all_of(detail, job, entries),
        };
        Self {
            sections: settings_sections(detail, entries),
            info: InfoLine::all_of(detail, usage, input.offset_ms),
            management,
            has_allowed: input.has_allowed,
            extensions: ExtensionLine::all_of(input, tr),
            used_by: DependencyLine::used_by(detail, entries),
            depends_on: DependencyLine::depends_on(detail, entries),
        }
    }

    pub fn shown(
        &self,
        asked: SettingsSection,
    ) -> Option<SettingsSection> {
        let has_it = self.sections.contains(&asked).then_some(asked);
        has_it.or(self.sections.first().copied())
    }
}
