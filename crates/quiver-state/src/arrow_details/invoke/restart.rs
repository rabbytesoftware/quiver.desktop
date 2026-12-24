use std::future::Future;
use std::time::Duration;

use tokio::time::Instant;

use super::attempt::Attempt;
use super::run_values::RunValues;
use super::StartAnswer;
use crate::arrow_details::banner::STOP;
use crate::arrow_details::tries::LaterClick;
use crate::arrow_details::variable_form::invalid_fields;
use crate::domain::{ArrowDetail, ArrowState, LastReturn};
use crate::queries::mutations::Variables;
use crate::store::ArrowStore;
use crate::{Error, Result};

const LONGEST_STOP: Duration = Duration::from_secs(300);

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
    before: Option<LastReturn>,
) -> Stop {
    let mut changes = arrows.store().subscribe();
    let mut stop = Stop::Asked;
    loop {
        stop = follow(stop, arrows.live_state(namespace));
        let has_ended = last_stop(arrows, namespace) != before;
        match stop {
            Stop::Done | Stop::Failed => return stop,
            Stop::Asked if has_ended => return Stop::Failed,
            Stop::Asked | Stop::Begun => {}
        }
        if changes.changed().await.is_err() {
            return Stop::Failed;
        }
    }
}

async fn stopped_before(
    limit: impl Future<Output = ()>,
    stopping: impl Future<Output = Stop>,
) -> Stop {
    tokio::select! {
        biased;
        stop = stopping => stop,
        () = limit => Stop::Failed,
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
        let stopping = wait_until_stopped(arrows, namespace, before);
        let stop = stopped_before(tokio::time::sleep(LONGEST_STOP), stopping).await;
        self.starts.still_on(&self.request.host)?;
        if stop != Stop::Done {
            return Err(Error::NotStopped {
                namespace: namespace.clone(),
            });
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
    use crate::domain::{Outcome, RuntimeUpdate};
    use crate::persistence::ArrowCatalogRecord;

    const GAME: &str = "game@stable";

    fn failed_stop() -> LastReturn {
        LastReturn {
            execution_id: Some("2".into()),
            method: "_stop".into(),
            outcome: Outcome::Failed,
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
        let arrows = running(Some(failed_stop()));
        assert_eq!(wait_until_stopped(&arrows, GAME, None).await, Stop::Failed);
    }

    #[tokio::test]
    async fn an_arrow_that_never_says_anything_ends_with_an_answer() {
        let arrows = running(Some(failed_stop()));
        let silent = wait_until_stopped(&arrows, GAME, Some(failed_stop()));
        assert_eq!(
            stopped_before(std::future::ready(()), silent).await,
            Stop::Failed
        );
        let ready = async { Stop::Done };
        assert_eq!(
            stopped_before(std::future::ready(()), ready).await,
            Stop::Done
        );
    }
}
