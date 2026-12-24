pub mod collections;
pub mod downloads;
mod extensions;
mod library;
mod popular;
pub mod route;
pub mod screens;
pub mod search;
#[cfg(test)]
pub mod testing;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use quiver_core_client::stores::MemorySecretStore;
use quiver_core_client::LocalConfig;
use quiver_state::domain::{ArrowState, RuntimeUpdate, LOCAL_CONNECTION_ID};
use quiver_state::library::merging::{CatalogUpdate, LibraryRead};

use self::library::{generated_count, DemoLibrary};
use crate::model::AppModel;
use crate::services::{AppServices, KeyringSecrets, NativeReleaseSource, ServicesConfig};

const MANY_ARROWS: usize = 200;

static DEMOS: AtomicUsize = AtomicUsize::new(0);

pub fn services(
    runtime: &'static tokio::runtime::Runtime
) -> crate::services::Result<Arc<AppServices>> {
    let folder = format!(
        "quiver-demo-{}-{}",
        std::process::id(),
        DEMOS.fetch_add(1, Ordering::Relaxed)
    );
    let scratch = std::env::temp_dir().join(folder);
    std::fs::create_dir_all(&scratch)
        .map_err(|e| crate::services::Error::Runtime(e.to_string()))?;
    let config = ServicesConfig {
        data_dir: scratch.clone(),
        local: LocalConfig::new(scratch.to_str(), None),
        secrets: Arc::new(MemorySecretStore::default()),
        arrow_secrets: Arc::new(KeyringSecrets::new(Arc::new(
            quiver_platform::MemorySecretStore::new(),
        ))),
        pages: None,
        release: Arc::new(NativeReleaseSource::new()),
        platform: quiver_platform::platform_key(),
        start_local: false,
    };
    Ok(Arc::new(runtime.block_on(AppServices::build(config))))
}

fn follow_library(model: &AppModel) {
    let services = &model.services;
    let (status, arrows) = services.arrows.with_status();
    services.library.enter(LOCAL_CONNECTION_ID);
    services.library.follow(&CatalogUpdate {
        host: LOCAL_CONNECTION_ID,
        status,
        arrows: &arrows,
        replaced: &[],
        read: LibraryRead::Complete(&[]),
    });
}

fn state_of(
    namespace: &str,
    state: ArrowState,
) -> RuntimeUpdate {
    RuntimeUpdate {
        namespace: namespace.into(),
        state,
        ..RuntimeUpdate::default()
    }
}

fn show(
    model: &AppModel,
    library: &DemoLibrary,
) {
    let arrows = &model.services.arrows;
    arrows.set_catalog(&library.records);
    for (record, state) in library.records.iter().zip(&library.states) {
        arrows.seed_initial_state(state_of(&record.namespace, *state));
    }
}

pub fn apply_scenario(
    model: &AppModel,
    scenario: &str,
) {
    let library = match scenario {
        "empty" => DemoLibrary::empty(),
        "extreme" => DemoLibrary::generated(MANY_ARROWS),
        _ => DemoLibrary::of_the_boards(),
    };
    show(model, &library);
    follow_library(model);
}

fn show_library(model: &AppModel) {
    let count = generated_count();
    let boards = DemoLibrary::of_the_boards();
    if count == 0 {
        return show(model, &boards);
    }
    let generated = DemoLibrary::generated(count);
    show(model, &boards.without_spinners().and(generated));
    let stopped = state_of(screens::APP_NAMESPACE, ArrowState::Ready);
    model.services.arrows.apply_runtime_update(stopped);
}

pub fn seed(model: &AppModel) {
    screens::seed(model);
    show_library(model);
    downloads::seed(model);
    follow_library(model);
    model
        .home
        .store()
        .update(|home| home.data = Some(popular::home()));
}
