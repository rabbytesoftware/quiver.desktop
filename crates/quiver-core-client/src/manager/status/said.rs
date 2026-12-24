use crate::types::CoreStatus;
use crate::Error;

pub(super) struct Said {
    pub turn: u64,
    pub status: CoreStatus,
    pub settled: CoreStatus,
    pub reason: Option<Error>,
}
