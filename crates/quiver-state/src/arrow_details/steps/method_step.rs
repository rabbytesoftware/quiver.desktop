use super::{StepFact, StepKind, StepLine, StepTitle};
use crate::domain::ArrowStepDefinition;
use crate::i18n::Translator;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodStep {
    pub kind: StepKind,
    pub title: StepTitle,
    pub fact: Option<StepFact>,
    pub needs_admin: bool,
    texts: Vec<String>,
}

fn texts(
    step: &ArrowStepDefinition,
    platform: &str,
) -> Vec<String> {
    let written = match step {
        ArrowStepDefinition::Run {
            command, timeout, ..
        } => vec![command, timeout],
        ArrowStepDefinition::Fetch {
            url,
            to,
            checksum,
            timeout,
            ..
        } => vec![url, to, checksum, timeout],
        ArrowStepDefinition::Signal { timeout, .. } => vec![timeout],
        _ => Vec::new(),
    };
    written
        .into_iter()
        .filter_map(|text| text.on(platform).cloned())
        .collect()
}

impl MethodStep {
    pub fn declared(
        step: &ArrowStepDefinition,
        platform: &str,
    ) -> Self {
        let needs_admin = match step {
            ArrowStepDefinition::Run { elevated, .. } => {
                elevated.on(platform).copied().unwrap_or_default()
            }
            _ => false,
        };
        Self {
            kind: StepKind::of(step),
            title: StepTitle::Own(step.title().into()),
            fact: StepFact::of(step, platform),
            needs_admin,
            texts: texts(step, platform),
        }
    }

    pub fn added_by_core(
        kind: StepKind,
        title: StepTitle,
    ) -> Self {
        Self {
            kind,
            title,
            fact: None,
            needs_admin: false,
            texts: Vec::new(),
        }
    }

    pub fn uses(
        &self,
        variable: &str,
    ) -> bool {
        let reference = format!("${{{variable}}}");
        self.texts.iter().any(|text| text.contains(&reference))
    }

    pub fn line(
        &self,
        tr: &Translator,
    ) -> StepLine {
        StepLine {
            title: self.title.read(tr),
            line: tr.t(self.kind.sentence()),
        }
    }
}
