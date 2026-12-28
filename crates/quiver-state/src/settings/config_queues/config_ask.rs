use serde_json::Value;
use tokio::sync::oneshot;

use super::Patched;
use crate::settings::ConfigView;
use crate::Error;

pub(super) enum ConfigAsk {
    Read(oneshot::Sender<crate::Result<ConfigView>>),
    Patch(Value, oneshot::Sender<Patched>),
}

impl ConfigAsk {
    pub fn turn_down(
        self,
        reason: Error,
    ) -> bool {
        match self {
            Self::Read(answer) => answer.send(Err(reason)).is_ok(),
            Self::Patch(_, answer) => answer.send(Err(reason)).is_ok(),
        }
    }
}
