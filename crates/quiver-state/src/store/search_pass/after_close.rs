use super::MAX_RECONNECTS;
use crate::core_api::CloseInfo;

const NORMAL: u16 = 1000;
const COMPLETED: &str = "completed";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AfterClose {
    Ignore,
    Complete,
    Fail,
    Reconnect,
}

impl AfterClose {
    pub(super) fn of(
        close: Option<&CloseInfo>,
        reconnects: u32,
    ) -> Self {
        let is_completed = |close: &CloseInfo| close.code == NORMAL && close.reason == COMPLETED;
        if close.is_some_and(is_completed) {
            return Self::Complete;
        }
        if reconnects >= MAX_RECONNECTS {
            return Self::Fail;
        }
        Self::Reconnect
    }
}
