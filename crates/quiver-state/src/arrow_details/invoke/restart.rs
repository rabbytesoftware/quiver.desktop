use super::Starts;
use crate::domain::ArrowState;
use crate::queries::mutations::Variables;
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

impl Starts {
    async fn stop_and_wait(
        &self,
        namespace: &str,
        variables: &Variables,
    ) -> Result<()> {
        let mut changes = self.arrows.store().subscribe();
        self.mutations.stop(namespace, variables).await?;
        let mut stop = Stop::Asked;
        while stop != Stop::Done {
            stop = follow(stop, self.arrows.live_state(namespace));
            let has_failed = stop == Stop::Failed;
            let waits = matches!(stop, Stop::Asked | Stop::Begun);
            if has_failed || (waits && changes.changed().await.is_err()) {
                return Err(Error::NotStopped {
                    namespace: namespace.into(),
                });
            }
        }
        Ok(())
    }

    pub(super) async fn restart(
        &self,
        host: &str,
        namespace: &str,
        variables: &Variables,
    ) -> Result<()> {
        self.stop_and_wait(namespace, variables).await?;
        self.still_on(host)?;
        self.mutations.execute_arrow(namespace, variables).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
