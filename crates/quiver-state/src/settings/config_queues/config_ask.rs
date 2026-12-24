use serde_json::Value;
use tokio::sync::oneshot;

use super::Patched;
use crate::settings::ConfigView;

pub(super) enum ConfigAsk {
    Read(oneshot::Sender<Result<ConfigView, String>>),
    Patch(Value, oneshot::Sender<Patched>),
}
