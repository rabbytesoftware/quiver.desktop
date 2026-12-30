use std::sync::Arc;

use super::{KeychainLimits, OwnRelease};
use crate::core_api::CoreApi;
use crate::downloads::DownloadStore;
use crate::queries::{Host, QueryClient};
use crate::saved_settings::SavedSettings;
use crate::store::ArrowStore;

#[derive(Clone)]
pub struct StartsDeps {
    pub api: Arc<dyn CoreApi>,
    pub host: Host,
    pub arrows: ArrowStore,
    pub downloads: DownloadStore,
    pub saved: SavedSettings,
    pub queries: QueryClient,
    pub release: Arc<dyn OwnRelease>,
    pub limits: KeychainLimits,
}
