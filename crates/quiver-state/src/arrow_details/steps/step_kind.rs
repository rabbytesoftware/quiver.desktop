use crate::domain::ArrowStepDefinition;
use crate::i18n::en::arrow_page::steps;
use crate::i18n::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    Run,
    Fetch,
    Extract,
    Portable,
    Signal,
    Dependencies,
    Expose,
    Unexpose,
    Other,
}

impl StepKind {
    pub fn of(step: &ArrowStepDefinition) -> Self {
        match step {
            ArrowStepDefinition::Run { .. } => Self::Run,
            ArrowStepDefinition::Fetch { .. } => Self::Fetch,
            ArrowStepDefinition::Extract { .. } => Self::Extract,
            ArrowStepDefinition::Portable { .. } => Self::Portable,
            ArrowStepDefinition::Signal { .. } => Self::Signal,
            ArrowStepDefinition::Dependencies { .. } => Self::Dependencies,
            ArrowStepDefinition::Expose { .. } => Self::Expose,
            ArrowStepDefinition::Unexpose { .. } => Self::Unexpose,
            ArrowStepDefinition::Other { .. } => Self::Other,
        }
    }

    pub fn named(name: &str) -> Self {
        match name {
            "run" => Self::Run,
            "fetch" => Self::Fetch,
            "extract" => Self::Extract,
            "portable" => Self::Portable,
            "signal" => Self::Signal,
            "dependencies" => Self::Dependencies,
            "expose" => Self::Expose,
            "unexpose" => Self::Unexpose,
            _ => Self::Other,
        }
    }

    pub fn sentence(self) -> Key {
        match self {
            Self::Run => steps::RUN,
            Self::Fetch => steps::FETCH,
            Self::Extract => steps::EXTRACT,
            Self::Portable => steps::PORTABLE,
            Self::Signal => steps::SIGNAL,
            Self::Dependencies => steps::DEPENDENCIES,
            Self::Expose => steps::EXPOSE,
            Self::Unexpose => steps::UNEXPOSE,
            Self::Other => steps::OTHER,
        }
    }
}
