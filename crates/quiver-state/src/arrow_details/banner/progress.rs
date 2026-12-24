use super::action::{EXECUTE, INSTALL, STOP, UNINSTALL, UPDATE};
use super::ProgressBlock;
use crate::domain::{ActiveRun, ArrowState, StepStatus};
use crate::downloads::JobStep;
use crate::i18n::en::design;
use crate::i18n::Translator;

const HALF_A_STEP: f32 = 0.5;

pub(super) fn method_of(run: &ActiveRun) -> &str {
    run.method.trim_start_matches('_')
}

fn verb(
    method: &str,
    state: ArrowState,
    tr: &Translator,
) -> String {
    let key = match (method, state) {
        (_, ArrowState::Draining) => design::VERB_DRAINING,
        (INSTALL, _) | ("", ArrowState::Installing) => design::VERB_INSTALLING,
        (UPDATE, _) | ("", ArrowState::Updating) => design::VERB_UPDATING,
        (UNINSTALL, _) | ("", ArrowState::Uninstalling) => design::VERB_UNINSTALLING,
        (STOP, _) | ("", _) => design::VERB_STOPPING,
        (EXECUTE, ArrowState::Stopping) => design::VERB_STOPPING,
        (EXECUTE, _) => design::VERB_STARTING,
        (custom, _) => return custom.to_string(),
    };
    tr.t(key)
}

pub fn share_done(run: &ActiveRun) -> Option<f32> {
    let total = run.steps.len();
    if total == 0 {
        return None;
    }
    let done: f32 = run
        .steps
        .iter()
        .map(|step| match step.status {
            StepStatus::Completed => 1.0,
            StepStatus::Running => HALF_A_STEP,
            StepStatus::Pending | StepStatus::Failed => 0.0,
        })
        .sum();
    Some(done / total as f32)
}

pub fn run_block(
    run: Option<&ActiveRun>,
    state: ArrowState,
    tr: &Translator,
) -> ProgressBlock {
    let method = run.map(method_of).unwrap_or_default();
    ProgressBlock {
        verb: verb(method, state, tr),
        line: run
            .and_then(JobStep::of)
            .map(|step| step.text(tr))
            .unwrap_or_default(),
        share: run.and_then(share_done),
        ..ProgressBlock::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::StepProgress;

    fn run(
        method: &str,
        statuses: &[StepStatus],
    ) -> ActiveRun {
        ActiveRun {
            method: method.into(),
            steps: statuses
                .iter()
                .enumerate()
                .map(|(index, status)| StepProgress {
                    index: index as u32,
                    title: format!("Step {}", index + 1),
                    status: *status,
                    step_type: "run".into(),
                    error: None,
                    note: None,
                    output: None,
                })
                .collect(),
            ..ActiveRun::default()
        }
    }

    #[test]
    fn a_running_step_counts_as_half_done() {
        use StepStatus::{Completed, Pending, Running};
        let block = run_block(
            Some(&run("backup", &[Completed, Running, Pending, Pending])),
            ArrowState::Running,
            &Translator::default(),
        );
        assert_eq!(
            block,
            ProgressBlock {
                verb: "backup".into(),
                line: "2/4 - Step 2".into(),
                share: Some(0.375),
                ..ProgressBlock::default()
            }
        );
    }

    #[test]
    fn the_verb_is_what_the_arrow_is_doing() {
        use ArrowState as S;
        let verb = |method: Option<&str>, state| {
            let run = method.map(|method| run(method, &[]));
            run_block(run.as_ref(), state, &Translator::default()).verb
        };
        for (method, state, expected) in [
            (Some("_install"), S::Installing, "Installing"),
            (None, S::Installing, "Installing"),
            (Some("_update"), S::Updating, "Updating"),
            (None, S::Updating, "Updating"),
            (Some("_uninstall"), S::Uninstalling, "Uninstalling"),
            (None, S::Uninstalling, "Uninstalling"),
            (Some("_stop"), S::Stopping, "Stopping"),
            (Some("_execute"), S::Stopping, "Stopping"),
            (None, S::Stopping, "Stopping"),
            (Some("_execute"), S::Draining, "Draining"),
            (Some("_execute"), S::Ready, "Starting"),
            (Some("wipe-cache"), S::Running, "wipe-cache"),
        ] {
            assert_eq!(verb(method, state), expected);
        }
    }
}
