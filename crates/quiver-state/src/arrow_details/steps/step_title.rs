use super::{StepFact, StepKind};
use crate::i18n::en::arrow_page::steps;
use crate::i18n::{Params, Translator};

const NAME: &str = "name";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepTitle {
    Own(String),
    Fact(StepFact),
    Kind(StepKind),
    AddsApp(String),
    AddsCommand(String),
    RemovesAdded,
}

impl StepTitle {
    pub fn of(
        title: &str,
        kind: StepKind,
        fact: Option<StepFact>,
    ) -> Self {
        if !title.trim().is_empty() {
            return Self::Own(title.into());
        }
        fact.map_or(Self::Kind(kind), Self::Fact)
    }

    pub fn read(
        &self,
        tr: &Translator,
    ) -> String {
        let named = |key, name: &str| tr.t_with(key, &Params::new().with(NAME, name));
        match self {
            Self::Own(title) => title.clone(),
            Self::Fact(fact) => fact.read(tr),
            Self::Kind(kind) => tr.t(kind.sentence()),
            Self::AddsApp(name) => named(steps::ADDS_APP, name),
            Self::AddsCommand(name) => named(steps::ADDS_COMMAND, name),
            Self::RemovesAdded => tr.t(steps::REMOVES_ADDED),
        }
    }
}
