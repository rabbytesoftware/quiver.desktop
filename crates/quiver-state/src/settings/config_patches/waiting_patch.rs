use serde_json::Value;
use tokio::sync::oneshot;

use crate::settings::{ConfigView, PatchResult};

pub struct WaitingPatch {
    pub patch: Value,
    pub answer: oneshot::Sender<Result<(PatchResult, ConfigView), String>>,
}
