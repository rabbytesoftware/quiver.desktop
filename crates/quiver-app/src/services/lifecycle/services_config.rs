use std::path::{Path, PathBuf};
use std::sync::Arc;

use quiver_core_client::stores::SecretStore;
use quiver_core_client::LocalConfig;
use quiver_platform::{platform_key, AppPaths};
use quiver_state::first_launch::DataFolder;
use quiver_state::saved_settings::Secrets;

use crate::services::arrow_windows::EmbeddedPages;
use crate::services::release_vars::{NativeReleaseSource, ReleaseSource};
use crate::services::secrets::KeyringSecrets;
use crate::services::Result;

pub struct ServicesConfig {
    pub data_dir: PathBuf,
    pub data_folder: DataFolder,
    pub local: LocalConfig,
    pub secrets: Arc<dyn SecretStore>,
    pub arrow_secrets: Arc<dyn Secrets>,
    pub pages: Option<Arc<EmbeddedPages>>,
    pub release: Arc<dyn ReleaseSource>,
    pub platform: String,
    pub start_local: bool,
}

impl ServicesConfig {
    pub fn from_environment(data_folder: DataFolder) -> Result<Self> {
        let paths = AppPaths::resolve()?;
        Ok(Self {
            data_dir: paths.data_dir().to_path_buf(),
            data_folder,
            local: LocalConfig::new(
                dev_checkout().as_deref(),
                LocalConfig::bundled_next_to_current_exe(),
            ),
            secrets: Arc::new(KeyringSecrets::keyring()),
            arrow_secrets: Arc::new(KeyringSecrets::keyring()),
            pages: Some(Arc::new(EmbeddedPages::new())),
            release: Arc::new(NativeReleaseSource::new()),
            platform: platform_key(),
            start_local: true,
        })
    }
}

fn dev_checkout() -> Option<String> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    crate_dir
        .ancestors()
        .nth(2)
        .map(|root| root.to_string_lossy().into_owned())
}
