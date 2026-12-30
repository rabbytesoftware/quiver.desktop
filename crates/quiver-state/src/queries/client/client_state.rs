use std::collections::HashMap;

use serde_json::Value;

use crate::queries::keys::QueryKey;

#[derive(Default)]
pub(super) struct ClientState {
    pub(super) data: HashMap<QueryKey, Value>,
    pub(super) invalidations: Vec<QueryKey>,
}
