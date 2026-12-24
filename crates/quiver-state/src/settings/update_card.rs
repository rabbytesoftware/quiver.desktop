use super::core_update::{build_core_update, CoreUpdateInput, CoreUpdateRows};
use crate::arrow_details::invoke::ActionFailure;
use crate::arrow_details::RunState;
use crate::domain::{ArrowEntry, ArrowState, LastReturn, Outcome};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateCard {
    pub host: String,
    pub available: Option<String>,
    pub update_pending: bool,
    pub recheck_pending: bool,
    pub update_error: Option<ActionFailure>,
    pub recheck_error: Option<ActionFailure>,
    pub last_run: Option<LastReturn>,
    pub last_run_for: Option<(RunState, String)>,
}

impl UpdateCard {
    pub fn follow_host(
        &mut self,
        host: &str,
    ) {
        if self.host != host {
            *self = Self {
                host: host.into(),
                ..Self::default()
            };
        }
    }

    pub fn begin_update(&mut self) {
        self.update_pending = true;
        self.update_error = None;
        self.recheck_error = None;
    }

    pub fn begin_recheck(&mut self) {
        self.recheck_pending = true;
        self.update_error = None;
        self.recheck_error = None;
    }

    fn failed_run(
        &self,
        state: ArrowState,
    ) -> Option<&LastReturn> {
        let last = self.last_run.as_ref()?;
        let has_failed = last.outcome == Outcome::Failed && state != ArrowState::Detached;
        has_failed.then_some(last)
    }

    pub fn rows(
        &self,
        row: &ArrowEntry,
    ) -> CoreUpdateRows {
        let state = RunState::from(row.state);
        build_core_update(&CoreUpdateInput {
            resolved_ref: &row.version,
            available_ref: self.available.as_deref(),
            state,
            update_pending: self.update_pending,
            recheck_pending: self.recheck_pending,
            update_error: self.update_error.as_ref(),
            recheck_error: self.recheck_error.as_ref(),
            failed_run: self.failed_run(row.state),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{example_steps, StepStatus};
    use crate::settings::core_update::CoreUpdateNote;

    #[test]
    fn a_run_that_failed_is_told_unless_core_lost_the_arrow() {
        let mut steps = example_steps(&[StepStatus::Failed]);
        steps[0].error = Some("exit 1".into());
        let failed = CoreUpdateNote::FailedRun(Some("exit 1".into()));
        for (outcome, state, expected) in [
            (Outcome::Failed, ArrowState::Ready, failed),
            (Outcome::Failed, ArrowState::Detached, CoreUpdateNote::None),
            (Outcome::Success, ArrowState::Ready, CoreUpdateNote::None),
            (Outcome::Cancelled, ArrowState::Ready, CoreUpdateNote::None),
            (Outcome::Unknown, ArrowState::Ready, CoreUpdateNote::None),
        ] {
            let card = UpdateCard {
                last_run: Some(LastReturn {
                    outcome,
                    steps: steps.clone(),
                    ..LastReturn::default()
                }),
                ..UpdateCard::default()
            };
            let row = ArrowEntry {
                state,
                ..ArrowEntry::default()
            };
            assert_eq!(card.rows(&row).note, expected, "{outcome:?} {state:?}");
        }
    }

    #[test]
    fn a_card_knows_nothing_of_another_host() {
        let on_local = UpdateCard {
            host: "local".into(),
            available: Some("v2".into()),
            last_run: Some(LastReturn::default()),
            last_run_for: Some((RunState::Ready, "v1".into())),
            ..UpdateCard::default()
        };
        let mut card = on_local.clone();
        card.follow_host("local");
        assert_eq!(card, on_local);
        card.follow_host("home-lab");
        assert_eq!(
            card,
            UpdateCard {
                host: "home-lab".into(),
                ..UpdateCard::default()
            }
        );
    }
}
