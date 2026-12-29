use std::sync::Arc;

use crate::connection::Backend;
use crate::core_api::CoreApi;
use crate::downloads::DownloadStore;
use crate::library::LibraryStore;
use crate::listeners::announce::SelfAnnounceHook;
use crate::listeners::{AnnouncedRows, Now};
use crate::persistence::{EntityCache, KeyValueStore};
use crate::queries::{Host, QueryClient};
use crate::saved_settings::SavedSettings;
use crate::store::{ArrowStore, StatusStore};
use crate::transport::ws_manager::WsManager;

pub struct ListenerDeps {
    pub api: Arc<dyn CoreApi>,
    pub ws: WsManager,
    pub backend: Arc<dyn Backend>,
    pub cache: Arc<EntityCache>,
    pub key_value: Arc<dyn KeyValueStore>,
    pub arrows: ArrowStore,
    pub library: LibraryStore,
    pub status: StatusStore,
    pub host: Host,
    pub downloads: DownloadStore,
    pub saved: SavedSettings,
    pub queries: Option<QueryClient>,
    pub announce: Arc<dyn SelfAnnounceHook>,
    pub announced_rows: Arc<AnnouncedRows>,
    pub now: Now,
}
