use crate::settings::{ConfigView, PatchResult, Rejection};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PatchRound {
    unanswered: usize,
    pub rejected: Vec<Rejection>,
    pub view: Option<ConfigView>,
    pub error: Option<String>,
}

impl PatchRound {
    pub fn begin(&mut self) {
        self.unanswered += 1;
    }

    pub fn is_open(&self) -> bool {
        self.unanswered > 0
    }

    pub fn answered(
        &mut self,
        answer: Result<(PatchResult, ConfigView), String>,
    ) {
        self.unanswered = self.unanswered.saturating_sub(1);
        match answer {
            Ok((result, view)) => {
                self.take_result(result);
                self.view = Some(view);
            }
            Err(message) => self.error = Some(message),
        }
    }

    fn take_result(
        &mut self,
        result: PatchResult,
    ) {
        let is_decided_anew = |key: &String| {
            let is_refused = result.rejected.iter().any(|refused| refused.key == *key);
            is_refused || result.applied.contains(key)
        };
        self.rejected
            .retain(|refused| !is_decided_anew(&refused.key));
        self.rejected.extend(result.rejected);
    }
}
