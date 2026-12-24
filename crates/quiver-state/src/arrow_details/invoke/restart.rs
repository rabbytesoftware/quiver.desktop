use tokio::time::Instant;

use super::attempt::Attempt;
use super::run_values::RunValues;
use super::StartAnswer;
use crate::arrow_details::banner::STOP;
use crate::arrow_details::run_failure::reason_of;
use crate::arrow_details::tries::LaterClick;
use crate::arrow_details::variable_form::invalid_fields;
use crate::domain::{ArrowDetail, ArrowState, LastReturn};
use crate::queries::mutations::Variables;
use crate::store::ArrowStore;
use crate::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stop {
    Asked,
    Begun,
    Done,
    Failed,
}

fn follow(
    before: Stop,
    state: Option<ArrowState>,
) -> Stop {
    match (before, state) {
        (_, Some(ArrowState::Ready | ArrowState::Outdated)) => Stop::Done,
        (_, Some(ArrowState::Stopping | ArrowState::Draining)) => Stop::Begun,
        (Stop::Asked, Some(ArrowState::Running)) => Stop::Asked,
        _ => Stop::Failed,
    }
}

fn last_stop(
    arrows: &ArrowStore,
    namespace: &str,
) -> Option<LastReturn> {
    let is_stop = |last: &LastReturn| last.method.trim_start_matches('_') == STOP;
    arrows.entry(namespace)?.last_return.filter(is_stop)
}

async fn wait_until_stopped(
    arrows: &ArrowStore,
    namespace: &str,
    before: Option<&LastReturn>,
    is_still_here: impl Fn() -> bool,
) -> Stop {
    let mut changes = arrows.store().subscribe();
    let mut stop = Stop::Asked;
    while is_still_here() {
        stop = follow(stop, arrows.live_state(namespace));
        let has_ended = last_stop(arrows, namespace).as_ref() != before;
        match stop {
            Stop::Done | Stop::Failed => return stop,
            Stop::Asked if has_ended => return Stop::Failed,
            Stop::Asked | Stop::Begun => {}
        }
        if changes.changed().await.is_err() {
            return Stop::Failed;
        }
    }
    Stop::Failed
}

fn why_it_runs_on(
    arrows: &ArrowStore,
    namespace: &str,
    before: Option<&LastReturn>,
) -> Error {
    let last = last_stop(arrows, namespace).filter(|last| Some(last) != before);
    Error::NotStopped {
        namespace: namespace.into(),
        reason: last.as_ref().and_then(reason_of),
    }
}

impl Attempt<'_> {
    async fn values_to_start(
        &self,
        detail: &ArrowDetail,
        values: &RunValues,
    ) -> Result<Variables> {
        let Some(latest) = values.missing_until else {
            return Ok(values.variables.clone());
        };
        let soon = Instant::now() + self.starts.limits.to_end;
        self.all_values(detail, latest.max(soon)).await
    }

    pub(super) async fn restart(
        &self,
        detail: &ArrowDetail,
        values: &mut RunValues,
    ) -> Result<StartAnswer> {
        let namespace = &self.request.namespace;
        let arrows = &self.starts.arrows;
        let before = last_stop(arrows, namespace);
        self.mutations.stop(namespace, &values.variables).await?;
        let is_still_here = || self.starts.still_on(&self.request.host).is_ok();
        let stop = wait_until_stopped(arrows, namespace, before.as_ref(), is_still_here).await;
        self.starts.still_on(&self.request.host)?;
        if stop != Stop::Done {
            return Err(why_it_runs_on(arrows, namespace, before.as_ref()));
        }
        values.variables = self.values_to_start(detail, values).await?;
        let invalid = invalid_fields(&detail.variables, &values.variables);
        if !invalid.is_empty() {
            return Ok(StartAnswer::FixValues(invalid));
        }
        self.starts.still_on(&self.request.host)?;
        if self.turn.later.try_give_up_after(LaterClick::End) {
            return Err(Error::Replaced {
                namespace: namespace.clone(),
            });
        }
        self.turn.later.mark_sent();
        self.mutations
            .execute_arrow(namespace, &values.variables)
            .await?;
        Ok(StartAnswer::Sent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{example_step, Outcome, RuntimeUpdate, StepProgress, StepStatus};
    use crate::persistence::ArrowCatalogRecord;

    const GAME: &str = "game@stable";

    fn failed_stop(reason: &str) -> LastReturn {
        let step = example_step(0, "Stop", StepStatus::Failed);
        LastReturn {
            execution_id: Some("2".into()),
            method: "_stop".into(),
            outcome: Outcome::Failed,
            steps: vec![StepProgress {
                error: Some(reason.into()),
                ..step
            }],
            ..LastReturn::default()
        }
    }

    fn running(last_return: Option<LastReturn>) -> ArrowStore {
        let arrows = ArrowStore::default();
        arrows.set_catalog(&[ArrowCatalogRecord {
            namespace: GAME.into(),
            ..ArrowCatalogRecord::default()
        }]);
        arrows.apply_runtime_update(RuntimeUpdate {
            namespace: GAME.into(),
            state: ArrowState::Running,
            last_return,
            ..RuntimeUpdate::default()
        });
        arrows
    }

    #[test]
    fn a_restart_goes_on_only_when_the_arrow_has_stopped() {
        use ArrowState as S;
        for (before, state, after) in [
            (Stop::Asked, Some(S::Running), Stop::Asked),
            (Stop::Asked, Some(S::Stopping), Stop::Begun),
            (Stop::Begun, Some(S::Draining), Stop::Begun),
            (Stop::Begun, Some(S::Ready), Stop::Done),
            (Stop::Asked, Some(S::Outdated), Stop::Done),
            (Stop::Begun, Some(S::Running), Stop::Failed),
            (Stop::Begun, Some(S::Detached), Stop::Failed),
            (Stop::Asked, None, Stop::Failed),
        ] {
            assert_eq!(follow(before, state), after);
        }
    }

    #[tokio::test]
    async fn a_stop_that_failed_between_two_looks_ends_the_wait() {
        let arrows = running(Some(failed_stop("still running after 30s")));
        assert_eq!(
            wait_until_stopped(&arrows, GAME, None, || true).await,
            Stop::Failed
        );
    }

    #[tokio::test]
    async fn the_wait_ends_when_another_host_is_shown() {
        let before = failed_stop("busy");
        let arrows = running(Some(before.clone()));
        let stop = wait_until_stopped(&arrows, GAME, Some(&before), || false).await;
        assert_eq!(stop, Stop::Failed);
    }

    #[test]
    fn an_arrow_that_runs_on_says_why_only_of_this_stop() {
        let before = failed_stop("still running after 30s");
        let arrows = running(Some(before.clone()));
        let said = |before| why_it_runs_on(&arrows, GAME, before).to_string();
        assert_eq!(said(None), "still running after 30s");
        assert_eq!(said(Some(&before)), "game@stable did not stop");
    }
}
