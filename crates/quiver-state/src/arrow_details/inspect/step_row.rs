use super::RowIcon;
use crate::arrow_details::steps::MethodStep;
use crate::domain::ArrowPort;
use crate::i18n::en::arrow_page::inspect as keys;
use crate::i18n::{Params, Translator};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepRow {
    pub icon: RowIcon,
    pub title: String,
    pub line: Option<String>,
    pub needs_admin: bool,
}

impl StepRow {
    pub(super) fn of_step(
        step: &MethodStep,
        tr: &Translator,
    ) -> Self {
        Self {
            icon: RowIcon::of(step),
            title: step.title.read(tr),
            line: step.fact.as_ref().map(|fact| fact.read(tr)),
            needs_admin: step.needs_admin,
        }
    }

    pub(super) fn of_port(
        port: &ArrowPort,
        tr: &Translator,
    ) -> Self {
        let title = Params::new()
            .with("number", port.default.to_string())
            .with("protocol", port.protocol.name());
        let line = match port.required {
            true => keys::REQUIRED,
            false => keys::OPTIONAL,
        };
        Self {
            icon: RowIcon::Port,
            title: tr.t_with(keys::USES_PORT, &title),
            line: Some(tr.t_with(line, &Params::new().with("name", port.name.as_str()))),
            needs_admin: false,
        }
    }
}
