use crate::arrow_details::steps::{MethodStep, StepKind, StepTitle};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowIcon {
    Download,
    Folder,
    Command,
    Stop,
    App,
    Terminal,
    Port,
    Remove,
    Other,
}

impl RowIcon {
    pub fn of(step: &MethodStep) -> Self {
        match (&step.title, step.kind) {
            (StepTitle::AddsApp(_), _) => Self::App,
            (StepTitle::AddsCommand(_), _) => Self::Terminal,
            (StepTitle::RemovesAdded, _) | (_, StepKind::Unexpose) => Self::Remove,
            (_, StepKind::Fetch) => Self::Download,
            (_, StepKind::Extract | StepKind::Portable) => Self::Folder,
            (_, StepKind::Run) => Self::Command,
            (_, StepKind::Signal) => Self::Stop,
            (_, StepKind::Expose) => Self::App,
            (_, StepKind::Dependencies | StepKind::Other) => Self::Other,
        }
    }
}
