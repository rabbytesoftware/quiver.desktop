mod patch_round;

use self::patch_round::PatchRound;
use super::{ConfigView, Patched, Rejection};

#[derive(Clone, PartialEq, Debug)]
pub struct EngineState {
    pub view: Option<ConfigView>,
    pub rejected: Vec<Rejection>,
    pub loading: bool,
    pub error: Option<String>,
    pub(super) round: PatchRound,
}

impl Default for EngineState {
    fn default() -> Self {
        Self {
            view: None,
            rejected: Vec::new(),
            loading: true,
            error: None,
            round: PatchRound::default(),
        }
    }
}

impl EngineState {
    pub fn begin_load(&mut self) {
        self.loading = true;
        self.error = None;
        self.rejected.clear();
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

    pub fn is_read(&self) -> bool {
        !self.loading && self.view.is_some() && self.error.is_none()
    }

    pub fn begin_patch(&mut self) {
        self.loading = true;
        self.round.begin();
    }

    pub fn patched(
        &mut self,
        answer: Patched,
    ) {
        self.round.answered(answer);
        if self.round.is_open() {
            return;
        }
        let round = std::mem::take(&mut self.round);
        self.loading = false;
        self.rejected = round.rejected;
        self.view = round.view.or(self.view.take());
    }

    pub fn why(
        &self,
        key: &str,
    ) -> Option<&str> {
        let refused = self.rejected.iter().find(|refused| refused.key == key);
        refused.map(|refused| refused.message.as_str())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::settings::PatchResult;
    use crate::Error;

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

    fn no() -> Patched {
        Err(Error::OldCore)
    }

    fn after(answers: Vec<Patched>) -> EngineState {
        let mut state = shown(7000);
        answers.iter().for_each(|_| state.begin_patch());
        for answer in answers {
            state.patched(answer);
        }
        state
    }

    #[test]
    fn a_load_that_failed_is_kept_and_a_patch_that_failed_changes_nothing() {
        assert_eq!(after(vec![no()]), shown(7000));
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
    fn a_failure_among_the_patches_leaves_what_the_others_changed() {
        let state = after(vec![no(), Ok((applied(FIRST), view(7100)))]);
        assert_eq!(state, shown(7100));
    }

    #[test]
    fn loading_again_forgets_what_was_refused_before() {
        let mut state = after(vec![Ok((refused(SECOND), view(7000)))]);
        assert_eq!(state.why(SECOND), Some("too low"));
        assert_eq!(state.why(FIRST), None);
        state.begin_load();
        state.loaded(Ok(view(7000)));
        assert_eq!(state, shown(7000));
    }

    #[test]
    fn it_is_read_from_an_answer_until_it_is_asked_for_again() {
        let mut state = shown(7000);
        assert!(state.is_read());
        state.begin_load();
        assert!(!state.is_read());
        state.loaded(Err("starting".into()));
        assert!(!state.is_read());
        assert!(!EngineState::default().is_read());
    }
}
