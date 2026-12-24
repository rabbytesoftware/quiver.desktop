use super::actions::{compute_actions, ArrowAction, ArrowActionKind, ArrowActionVariant};
use super::progress::{build_progress, verb_for, ProgressControl};
use crate::arrow_details::facts::{ArrowFacts, StepSpec};
use crate::arrow_details::status::RunState;
use crate::i18n::{en::arrow, en::design, Key};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ActionInfo {
    pub title: Key,
    pub steps: Vec<StepSpec>,
    pub uses_variables: Vec<String>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ActionButton {
    pub kind: ArrowActionKind,
    pub label: Key,
    pub variant: ArrowActionVariant,
    pub enabled: bool,
    pub busy: bool,
    pub info: Option<ActionInfo>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum ActionSlot {
    Button(ActionButton),
    Progress(ProgressControl),
}

#[derive(Clone, PartialEq, Debug)]
pub struct ActionRow {
    pub slots: Vec<ActionSlot>,
    pub show_settings: bool,
    pub show_methods: bool,
}

impl ActionRow {
    pub fn progress(&self) -> Option<&ProgressControl> {
        self.slots.iter().find_map(|slot| match slot {
            ActionSlot::Progress(p) => Some(p),
            ActionSlot::Button(_) => None,
        })
    }

    pub fn button(
        &self,
        kind: ArrowActionKind,
    ) -> Option<&ActionButton> {
        self.slots.iter().find_map(|slot| match slot {
            ActionSlot::Button(b) if b.kind == kind => Some(b),
            _ => None,
        })
    }
}

fn stopping_verb(state: RunState) -> Option<Key> {
    match state {
        RunState::Draining => Some(design::VERB_DRAINING),
        RunState::Stopping => Some(design::VERB_STOPPING),
        _ => None,
    }
}

fn button(
    action: &ArrowAction,
    busy: bool,
    switching: bool,
) -> ActionButton {
    let label = if busy {
        action.busy_label.unwrap_or(action.label)
    } else {
        action.label
    };
    ActionButton {
        kind: action.kind,
        label,
        variant: action.variant,
        enabled: !(busy || action.force_busy || action.force_disabled || switching),
        busy,
        info: (!action.steps.is_empty()).then(|| ActionInfo {
            title: action.label,
            steps: action.steps.clone(),
            uses_variables: action.uses_variables.clone(),
        }),
    }
}

pub fn build_action_row(
    facts: &ArrowFacts,
    pending: Option<ArrowActionKind>,
    switching: bool,
) -> ActionRow {
    let mut slots = Vec::new();
    for action in compute_actions(facts) {
        let in_flight = action.force_busy || pending == Some(action.kind);
        let verb = in_flight
            .then(|| verb_for(action.kind, stopping_verb(facts.state)))
            .flatten();
        match verb {
            Some(verb) => slots.push(ActionSlot::Progress(build_progress(
                verb,
                facts.active_run.as_ref(),
                &action.steps,
            ))),
            None => slots.push(ActionSlot::Button(button(&action, in_flight, switching))),
        }
    }
    if slots.iter().any(|s| matches!(s, ActionSlot::Progress(_))) {
        let running = matches!(facts.state, RunState::Running | RunState::Detached);
        slots.retain(|s| match s {
            ActionSlot::Progress(_) => true,
            ActionSlot::Button(b) => running && b.kind == ArrowActionKind::Stop,
        });
    }
    ActionRow {
        slots,
        show_settings: !facts.variable_names.is_empty(),
        show_methods: facts.lifecycle.is_some() || !facts.methods.is_empty(),
    }
}

pub const INFO_LABEL: Key = arrow::ACTION_INFO;
