use std::sync::Arc;

use super::CoreApi;

#[derive(Clone)]
pub struct PinnedApi {
    pub host: String,
    pub api: Arc<dyn CoreApi>,
}
