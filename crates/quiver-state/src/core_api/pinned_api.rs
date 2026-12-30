use std::sync::Arc;

use super::CoreApi;
use crate::transport::api::RawFetch;

#[derive(Clone)]
pub struct PinnedApi {
    pub host: String,
    pub api: Arc<dyn CoreApi>,
    pub raw: Arc<dyn RawFetch>,
}
