mod patch_round;

use self::patch_round::PatchRound;
use super::engine::{ConfigView, PatchResult, Rejection};

const PORTS: &str = "netbridge";

#[derive(Clone, PartialEq, Debug)]
pub struct EngineState {
    pub view: Option<ConfigView>,
    pub rejected: Vec<Rejection>,
    pub loading: bool,
    pub error: Option<String>,
    pub patch_error: Option<String>,
    pub(super) round: PatchRound,
}

impl Default for EngineState {
    fn default() -> Self {
        Self {
            view: None,
            rejected: Vec::new(),
            loading: true,
            error: None,
            patch_error: None,
            round: PatchRound::default(),
        }
    }
}

impl EngineState {
    pub fn begin_load(&mut self) {
        self.loading = true;
        self.error = None;
        self.rejected.clear();
        self.patch_error = None;
    }

    pub fn loaded(
        &mut self,
        result: Result<ConfigView, String>,
    ) {
        self.loading = self.round.is_open();
        match result {
            Ok(view) => self.view = Some(view),
            Err(message) => self.error = Some(message),
        }
    }

    pub fn begin_patch(&mut self) {
        self.loading = true;
        self.patch_error = None;
        self.round.begin();
    }

    pub fn patched(
        &mut self,
        result: Result<(PatchResult, ConfigView), String>,
    ) {
        self.round.answered(result);
        if self.round.is_open() {
            return;
        }
        let round = std::mem::take(&mut self.round);
        self.loading = false;
        self.rejected = round.rejected;
        self.patch_error = round.error;
        self.view = round.view.or(self.view.take());
    }

    pub fn why(
        &self,
        key: &str,
    ) -> Option<&str> {
        let refused = self.rejected.iter().find(|refused| refused.key == key);
        refused.map(|refused| refused.message.as_str())
    }

    pub fn port_was_rejected(
        &self,
        key: &str,
    ) -> bool {
        self.why(&format!("{PORTS}.{key}")).is_some()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const FIRST: &str = "netbridge.ephemeral_port_start";
    const SECOND: &str = "netbridge.ephemeral_port_end";

    fn view(first: u16) -> ConfigView {
        let config = json!({"netbridge": {"ephemeral_port_start": first}});
        ConfigView {
            running: config.clone(),
            configured: config.clone(),
            defaults: config,
            restart_required: Vec::new(),
            corrected: Vec::new(),
        }
    }

    fn refusal(key: &str) -> Rejection {
        Rejection {
            key: key.into(),
            message: "too low".into(),
        }
    }

    fn applied(key: &str) -> PatchResult {
        PatchResult {
            applied: vec![key.into()],
            rejected: Vec::new(),
        }
    }

    fn refused(key: &str) -> PatchResult {
        PatchResult {
            applied: Vec::new(),
            rejected: vec![refusal(key)],
        }
    }

    fn shown(first: u16) -> EngineState {
        let mut state = EngineState::default();
        state.loaded(Ok(view(first)));
        state
    }

    fn after(answers: Vec<Result<(PatchResult, ConfigView), String>>) -> EngineState {
        let mut state = shown(7000);
        answers.iter().for_each(|_| state.begin_patch());
        for answer in answers {
            state.patched(answer);
        }
        state
    }

    #[test]
    fn a_load_that_failed_and_a_patch_that_failed_are_told_apart() {
        let wanted = EngineState {
            patch_error: Some("nope".into()),
            ..shown(7000)
        };
        assert_eq!(after(vec![Err("nope".into())]), wanted);
        let mut unread = EngineState::default();
        unread.begin_load();
        unread.loaded(Err("boom".into()));
        let wanted = EngineState {
            loading: false,
            error: Some("boom".into()),
            ..EngineState::default()
        };
        assert_eq!(unread, wanted);
    }

    #[test]
    fn nothing_changes_until_the_last_patch_is_answered() {
        let mut state = shown(7000);
        state.begin_patch();
        state.begin_patch();
        let waiting = |state: &EngineState| (state.loading, state.view.clone());
        assert_eq!(waiting(&state), (true, Some(view(7000))));
        state.patched(Ok((applied(FIRST), view(7100))));
        assert_eq!(waiting(&state), (true, Some(view(7000))));
        state.patched(Ok((applied(FIRST), view(7200))));
        assert_eq!(state, shown(7200));
    }

    #[test]
    fn what_was_refused_stays_told_unless_the_same_key_was_taken_later() {
        for (later, wanted) in [
            (applied(SECOND), vec![refusal(FIRST)]),
            (applied(FIRST), vec![]),
            (refused(FIRST), vec![refusal(FIRST)]),
            (refused(SECOND), vec![refusal(FIRST), refusal(SECOND)]),
        ] {
            let state = after(vec![
                Ok((refused(FIRST), view(7000))),
                Ok((later, view(7000))),
            ]);
            assert_eq!(state.rejected, wanted);
        }
    }

    #[test]
    fn a_failure_among_the_patches_is_told_at_their_end() {
        let state = after(vec![Err("nope".into()), Ok((applied(FIRST), view(7100)))]);
        let wanted = EngineState {
            patch_error: Some("nope".into()),
            ..shown(7100)
        };
        assert_eq!(state, wanted);
    }

    #[test]
    fn loading_again_forgets_what_was_refused_before() {
        let mut state = after(vec![Ok((refused(SECOND), view(7000)))]);
        assert_eq!(state.why(SECOND), Some("too low"));
        assert!(state.port_was_rejected("ephemeral_port_end"));
        assert!(!state.port_was_rejected("ephemeral_port_start"));
        state.begin_load();
        state.loaded(Ok(view(7000)));
        assert_eq!(state, shown(7000));
    }
}
