use std::path::PathBuf;
use std::sync::Arc;

use quiver_app::services::{ChannelEvents, KeyringSecrets, NativeReleaseSource, ServicesConfig};
use quiver_core_client::stores::{MemorySecretStore, MemorySettingsStore};
use quiver_core_client::{ConnectionManager, LocalConfig, LocalHost, ManagerDeps};
use quiver_state::first_launch::DataFolder;

pub struct LocalSetup {
    pub checkout: tempfile::TempDir,
    pub data: tempfile::TempDir,
    pub socket: PathBuf,
}

impl LocalSetup {
    pub fn new() -> Self {
        let checkout = tempfile::tempdir().unwrap();
        let socket = socket_of(&local_config(&checkout));
        Self {
            checkout,
            data: tempfile::tempdir().unwrap(),
            socket,
        }
    }

    pub fn local_config(&self) -> LocalConfig {
        local_config(&self.checkout)
    }

    pub fn manager(&self) -> (Arc<ConnectionManager>, Arc<ChannelEvents>) {
        let events = Arc::new(ChannelEvents::new());
        let manager = ConnectionManager::new(ManagerDeps {
            local: self.local_config(),
            settings: Arc::new(MemorySettingsStore::new()),
            secrets: Arc::new(MemorySecretStore::new()),
            events: events.clone(),
            self_announce: None,
            is_seen: Arc::new(|| true),
        });
        (Arc::new(manager), events)
    }

    pub fn config(&self) -> ServicesConfig {
        ServicesConfig {
            data_dir: self.data.path().to_path_buf(),
            data_folder: DataFolder::InUse,
            local: local_config(&self.checkout),
            secrets: Arc::new(KeyringSecrets::new(Arc::new(
                quiver_platform::MemorySecretStore::new(),
            ))),
            arrow_secrets: Arc::new(KeyringSecrets::new(Arc::new(
                quiver_platform::MemorySecretStore::new(),
            ))),
            pages: None,
            release: Arc::new(NativeReleaseSource::new()),
            platform: "linux/amd64".into(),
            start_local: true,
        }
    }
}

impl Drop for LocalSetup {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.socket);
    }
}

fn local_config(checkout: &tempfile::TempDir) -> LocalConfig {
    LocalConfig::new(checkout.path().to_str(), None)
}

fn socket_of(config: &LocalConfig) -> PathBuf {
    let LocalHost::Unix(path) = config.host();
    PathBuf::from(path)
}
