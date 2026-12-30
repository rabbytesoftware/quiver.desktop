use serde::Deserialize;

use super::SessionToken;

#[derive(Deserialize)]
pub(super) struct RedeemEnvelope {
    pub(super) data: Option<SessionToken>,
}
