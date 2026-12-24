use quiver_state::arrow_details::invoke::ActionFailure;
use quiver_state::arrow_details::status::{problem_message, LastRunFacts};
use quiver_state::arrow_details::RunState;
use quiver_state::domain::ArrowEntry;
use quiver_state::settings::core_update::{build_core_update, CoreUpdateInput, CoreUpdateRows};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateCard {
    pub(super) host: String,
    pub(super) available: Option<String>,
    pub(super) update_pending: bool,
    pub(super) recheck_pending: bool,
    pub(super) update_error: Option<ActionFailure>,
    pub(super) recheck_error: Option<ActionFailure>,
    pub(super) last_run: Option<LastRunFacts>,
    pub(super) last_run_for: Option<(RunState, String)>,
}

impl UpdateCard {
    pub(super) fn follow_host(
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

    pub(super) fn begin_update(&mut self) {
        self.update_pending = true;
        self.update_error = None;
        self.recheck_error = None;
    }

    pub(super) fn begin_recheck(&mut self) {
        self.recheck_pending = true;
        self.update_error = None;
        self.recheck_error = None;
    }

    pub(super) fn rows(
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
            problem: problem_message(state, self.last_run.as_ref()).as_ref(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_knows_nothing_of_another_host() {
        let on_local = UpdateCard {
            host: "local".into(),
            available: Some("v2".into()),
            last_run: Some(LastRunFacts::default()),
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
