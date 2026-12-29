mod no_pages;
mod services_config;

use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};

use quiver_arrow_host::ArrowHosts;
use quiver_core_client::console::ConsoleExecManager;
use quiver_core_client::self_announce::LocalSelfAnnounce;
use quiver_core_client::{
    ConnectionManager, LocalConfig, ManagerDeps, MissingRoutes, SelfAnnounce, SelfAnnounceConfig,
};
use quiver_platform::presence::{Comeback, Presence, Returns};
use quiver_platform::{fdlimit, ARROW_SETTINGS_FILE, LIBRARY_FILE};
use quiver_state::arrow_details::invoke::{KeychainLimits, Starts};
use quiver_state::connection::{
    setup_connection_listeners, Backend, ConnectionListeners, ConnectionStore,
};
use quiver_state::core_api::CoreApi;
use quiver_state::domain::LOCAL_CONNECTION_ID;
use quiver_state::downloads::{DownloadStore, HostDownloads};
use quiver_state::first_launch::DataFolder;
use quiver_state::library::LibraryStore;
use quiver_state::listeners::{setup_listeners, AnnouncedRows, ListenerDeps, Listeners};
use quiver_state::persistence::{EntityCache, KeyValueStore, LeftCore};
use quiver_state::queries::{Host, QueryClient};
use quiver_state::saved_settings::SavedSettings;
use quiver_state::settings::ConfigQueues;
use quiver_state::store::{ArrowStore, StatusStore};
use quiver_state::transport::ws_manager::WsManager;
use tokio::runtime::{Handle, Runtime};

use crate::services::announce::{NoAnnounce, StoredRows};
use crate::services::arrow_host::CoreUpstream;
use crate::services::arrow_windows::{ArrowWindows, EmbeddedPages, PageLauncher};
use crate::services::backend::{tell_when_announced, NativeBackend};
use crate::services::core_api::TransportCoreApi;
use crate::services::events::ChannelEvents;
use crate::services::own_release::ReleaseOfThisApp;
use crate::services::release_vars::ReleaseSource;
use crate::services::saved_files::{ArrowSettingsFile, LibraryFile};
use crate::services::settings::{FileKeyValue, FileSettings};
use crate::services::{system_time, Error, Result};

use self::no_pages::NoPages;
pub use self::services_config::ServicesConfig;

const STATE_FILE: &str = "state.json";

pub struct AppServices {
    pub manager: Arc<ConnectionManager>,
    presence: Presence,
    pub api: Arc<dyn CoreApi>,
    pub backend: Arc<dyn Backend>,
    pub arrows: ArrowStore,
    pub library: LibraryStore,
    pub status: StatusStore,
    pub host: Host,
    pub downloads: DownloadStore,
    pub saved: SavedSettings,
    pub starts: Starts,
    pub core_config: ConfigQueues,
    pub connections: ConnectionStore,
    pub queries: QueryClient,
    pub cache: Arc<EntityCache>,
    pub key_value: Arc<dyn KeyValueStore>,
    pub data_folder: DataFolder,
    pub arrow_windows: ArrowWindows,
    pub pages: Option<Arc<EmbeddedPages>>,
    pub release: Arc<dyn ReleaseSource>,
    pub console: Arc<ConsoleExecManager>,
    left_core: LeftCore,
    starter: String,
    handle: Handle,
    shut_down: tokio::sync::Mutex<bool>,
    listeners: Mutex<Option<(Listeners, ConnectionListeners)>>,
    runtime: Mutex<Option<Runtime>>,
}

fn taking_over(
    left_core: &LeftCore,
    local: LocalConfig,
) -> LocalConfig {
    match left_core.take() {
        Ok(Some(starter)) => local.taking_over(&starter),
        Ok(None) => local,
        Err(why) => {
            log::warn!("whether a quiver.core was left for this Quiver is not known: {why}");
            local
        }
    }
}

impl AppServices {
    pub fn start(data_folder: DataFolder) -> Result<Self> {
        let outcome = fdlimit::raise();
        let level = match outcome {
            fdlimit::Outcome::Failed(_) => log::Level::Warn,
            _ => log::Level::Info,
        };
        log::log!(level, "{outcome}");
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("quiver-runtime")
            .build()
            .map_err(|e| Error::Runtime(e.to_string()))?;
        let services =
            runtime.block_on(Self::build(ServicesConfig::from_environment(data_folder)?));
        *services
            .runtime
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(runtime);
        Ok(services)
    }

    pub async fn build(config: ServicesConfig) -> Self {
        let events = Arc::new(ChannelEvents::new());
        let settings = Arc::new(FileSettings::new(&config.data_dir));
        let key_value: Arc<dyn KeyValueStore> =
            Arc::new(FileKeyValue::open(config.data_dir.join(STATE_FILE)));
        let arrows = ArrowStore::default();
        let library = LibraryStore::new(Arc::new(LibraryFile::open(
            &config.data_dir.join(LIBRARY_FILE),
        )));

        let on_adopted = {
            let arrows = arrows.clone();
            Arc::new(move || arrows.refresh_catalog())
        };
        let build = config.release.build_info();
        let left_core = LeftCore::new(key_value.clone());
        let local = taking_over(&left_core, config.local);
        let starter = local.starter();
        let announced_rows = Arc::new(AnnouncedRows::open(key_value.clone(), LOCAL_CONNECTION_ID));
        let announce: Arc<dyn SelfAnnounce> = Arc::new(LocalSelfAnnounce::new(
            SelfAnnounceConfig {
                build_tag: build.tag,
                build_channel: build.channel,
            },
            Some(Arc::new(StoredRows::new(announced_rows.clone()))),
            Some(on_adopted),
        ));

        let presence = Presence::default();
        let sight = presence.clone();
        let manager = Arc::new(ConnectionManager::new(ManagerDeps {
            local,
            settings,
            secrets: config.secrets,
            events: events.clone(),
            self_announce: Some(announce),
            is_seen: Arc::new(move || sight.is_seen()),
        }));
        let api: Arc<dyn CoreApi> = Arc::new(TransportCoreApi::new(manager.clone()));
        let backend: Arc<dyn Backend> = Arc::new(NativeBackend::new(
            manager.clone(),
            events.clone(),
            config.platform,
        ));

        let status = StatusStore::default();
        let connections = ConnectionStore::default();
        let queries = QueryClient::new();
        let cache = Arc::new(EntityCache::with_persistence(key_value.clone()));
        let ws = WsManager::new(api.clone());
        let host = Host::new(api.clone(), Arc::new(MissingRoutes::default()));
        let downloads = DownloadStore::default();
        let saved_file = ArrowSettingsFile::open(&config.data_dir.join(ARROW_SETTINGS_FILE));
        let saved = SavedSettings::new(Arc::new(saved_file), config.arrow_secrets);

        let connection_listeners =
            setup_connection_listeners(backend.clone(), connections.clone()).await;
        let listeners = setup_listeners(ListenerDeps {
            api: api.clone(),
            ws,
            backend: backend.clone(),
            cache: cache.clone(),
            key_value: key_value.clone(),
            arrows: arrows.clone(),
            library: library.clone(),
            status: status.clone(),
            host: host.clone(),
            downloads: downloads.clone(),
            saved: saved.clone(),
            queries: Some(queries.clone()),
            announce: Arc::new(NoAnnounce),
            announced_rows,
            now: Arc::new(system_time),
        })
        .await;
        if config.start_local {
            let start = manager.clone();
            tokio::spawn(async move {
                let announcing = start.start().await;
                let told = crate::e2e_bridge::signal;
                tell_when_announced(LOCAL_CONNECTION_ID.into(), announcing, told).await;
            });
        }

        let upstream = Arc::new(CoreUpstream::new(manager.clone()));
        let launcher = config.pages.clone().map_or_else(
            || Arc::new(NoPages) as Arc<dyn PageLauncher>,
            |pages| pages as Arc<dyn PageLauncher>,
        );
        let starts = Starts::new(
            api.clone(),
            host.clone(),
            arrows.clone(),
            saved.clone(),
            queries.clone(),
            Arc::new(ReleaseOfThisApp::new(config.release.clone())),
            KeychainLimits::default(),
        );
        let core_config = ConfigQueues::new(api.clone(), Handle::current());
        let arrow_windows = ArrowWindows::new(launcher, Arc::new(ArrowHosts::new()), upstream);

        Self {
            manager,
            presence,
            api,
            backend,
            arrows,
            library,
            status,
            host,
            downloads,
            saved,
            starts,
            core_config,
            connections,
            queries,
            cache,
            key_value,
            data_folder: config.data_folder,
            arrow_windows,
            pages: config.pages,
            release: config.release,
            console: Arc::new(ConsoleExecManager::new()),
            left_core,
            starter,
            handle: Handle::current(),
            shut_down: tokio::sync::Mutex::new(false),
            listeners: Mutex::new(Some((listeners, connection_listeners))),
            runtime: Mutex::new(None),
        }
    }

    pub fn watch_returns(&self) -> Option<Returns> {
        let manager = self.manager.clone();
        let watched = self
            .presence
            .watch(move |comeback| tell(&manager, comeback));
        watched.inspect_err(|error| log::warn!("{error}")).ok()
    }

    pub fn on_comeback(&self) -> Rc<dyn Fn(Comeback)> {
        let manager = self.manager.clone();
        Rc::new(move |comeback| tell(&manager, comeback))
    }

    pub fn handle(&self) -> &Handle {
        &self.handle
    }

    pub async fn shutdown_async(&self) {
        let mut done = self.shut_down.lock().await;
        if *done {
            return;
        }
        self.arrow_windows.shutdown();
        self.listeners
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        self.console.cancel_all();
        self.end_our_core().await;
        *done = true;
    }

    async fn end_our_core(&self) {
        let is_replaced = self
            .downloads
            .read(LOCAL_CONNECTION_ID, HostDownloads::is_installing_quiver);
        if !is_replaced {
            return self.manager.shutdown().await;
        }
        if let Err(why) = self.left_core.keep(&self.starter) {
            log::error!("the next Quiver won't know the quiver.core that is left: {why}");
        }
        log::info!("quiver.core goes on, because it installs another Quiver");
    }

    pub fn shutdown(&self) {
        self.handle.block_on(self.shutdown_async());
    }
}

fn tell(
    manager: &ConnectionManager,
    comeback: Comeback,
) {
    match comeback {
        Comeback::Awake => manager.computer_woke(),
        Comeback::InSight => manager.window_shown(),
        Comeback::Focused => manager.window_focused(),
    }
}

impl Drop for AppServices {
    fn drop(&mut self) {
        let runtime = self
            .runtime
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let Some(runtime) = runtime else {
            return;
        };
        if !*self.shut_down.get_mut() {
            runtime.block_on(self.shutdown_async());
        }
        runtime.shutdown_background();
    }
}

#[cfg(test)]
mod tests {
    use quiver_core_client::stores::MemorySecretStore;
    use std::path::Path;

    use quiver_state::domain::{
        DownloadJob, DownloadQueue, DownloadStage, QUIVER_DESKTOP_NAMESPACE,
    };
    use quiver_state::first_launch::FirstLaunch;
    use quiver_state::saved_settings::MemorySecrets;

    use super::*;
    use crate::instance::{claim_folder, Claim, Start};
    use crate::services::NativeReleaseSource;

    async fn built_in(
        folder: &Path,
        data_folder: DataFolder,
    ) -> AppServices {
        AppServices::build(ServicesConfig {
            data_dir: folder.into(),
            data_folder,
            local: LocalConfig::new(folder.to_str(), None),
            secrets: Arc::new(MemorySecretStore::default()),
            arrow_secrets: Arc::new(MemorySecrets::default()),
            pages: None,
            release: Arc::new(NativeReleaseSource::new()),
            platform: quiver_platform::platform_key(),
            start_local: false,
        })
        .await
    }

    #[tokio::test]
    async fn the_first_start_in_a_new_folder_shows_its_card_and_a_later_one_does_not() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("quiver");
        for wanted in [FirstLaunch::Waiting, FirstLaunch::Over] {
            let Claim { data_folder, start } = claim_folder(&folder);
            assert!(matches!(start, Start::First(Ok(_))), "{start:?}");
            let services = built_in(&folder, data_folder).await;
            let shown = FirstLaunch::load(services.key_value.as_ref(), services.data_folder);
            assert_eq!(shown, wanted);
            services.shutdown_async().await;
        }
    }

    #[tokio::test]
    async fn the_saved_settings_and_the_library_know_when_their_file_was_damaged() {
        for (text, is_damaged) in [("nope", true), ("{}", false)] {
            let dir = tempfile::tempdir().unwrap();
            for name in [ARROW_SETTINGS_FILE, LIBRARY_FILE] {
                std::fs::write(dir.path().join(name), text).unwrap();
            }
            let services = built_in(dir.path(), DataFolder::InUse).await;
            assert_eq!(services.saved.unreadable().snapshot(), is_damaged);
            assert_eq!(services.library.unreadable().snapshot(), is_damaged);
            services.shutdown_async().await;
        }
    }

    fn runs(
        stage: DownloadStage,
        services: &AppServices,
    ) {
        let own = DownloadJob {
            namespace: QUIVER_DESKTOP_NAMESPACE.into(),
            stage,
            ..DownloadJob::default()
        };
        let queue = DownloadQueue {
            jobs: vec![own],
            ..DownloadQueue::default()
        };
        services.downloads.set_queue(LOCAL_CONNECTION_ID, queue);
    }

    #[tokio::test]
    async fn the_core_that_installs_quiver_is_left_for_the_run_that_comes_next() {
        let dir = tempfile::tempdir().unwrap();
        let first = built_in(dir.path(), DataFolder::InUse).await;
        runs(DownloadStage::Installing, &first);
        first.shutdown_async().await;
        let next = built_in(dir.path(), DataFolder::InUse).await;
        assert_eq!(next.starter, first.starter);
        assert_eq!(next.left_core.take(), Ok(None));
        runs(DownloadStage::Installing, &next);
        next.shutdown_async().await;
        let last = built_in(dir.path(), DataFolder::InUse).await;
        assert_eq!(last.starter, first.starter);
        last.shutdown_async().await;
        let after = built_in(dir.path(), DataFolder::InUse).await;
        assert_ne!(after.starter, first.starter);
    }

    #[tokio::test]
    async fn no_other_quit_keeps_who_started_core() {
        let dir = tempfile::tempdir().unwrap();
        for stage in [DownloadStage::Downloading, DownloadStage::Done] {
            let services = built_in(dir.path(), DataFolder::InUse).await;
            runs(stage, &services);
            services.shutdown_async().await;
            assert_eq!(services.left_core.take(), Ok(None), "{stage:?}");
        }
    }
}
