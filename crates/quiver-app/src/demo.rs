pub mod arrow;
pub mod collections;
pub mod console;
mod core_answer;
pub mod downloads;
mod extensions;
mod library;
mod opening;
mod pictures;
mod popular;
pub mod route;
mod scenario;
pub mod screens;
pub mod search;
pub mod settings;
mod stage;
#[cfg(test)]
pub mod testing;

use std::path::Path;
use std::sync::Arc;

use quiver_core_client::stores::MemorySecretStore;
use quiver_core_client::LocalConfig;
use quiver_state::domain::{
    ArrowState, ConnectionStatus, Home, RuntimeUpdate, LOCAL_CONNECTION_ID,
};
use quiver_state::library::merging::{CatalogUpdate, LibraryRead};
use quiver_state::library::placement::{Dragged, Landing};
use quiver_state::library::tree::TreeNode;

pub use self::core_answer::CoreAnswer;
use self::library::{generated_count, DemoLibrary};
pub use self::opening::Opening;
pub use self::scenario::Scenario;
use self::stage::Stage;
use crate::model::AppModel;
use crate::services::{AppServices, KeyringSecrets, NativeReleaseSource, ServicesConfig};

const MANY_ARROWS: usize = 200;
const IN_THE_FOLDER: usize = 3;

pub fn services(
    runtime: &tokio::runtime::Runtime,
    folder: &Path,
) -> crate::services::Result<Arc<AppServices>> {
    std::fs::create_dir_all(folder).map_err(|e| crate::services::Error::Runtime(e.to_string()))?;
    let config = ServicesConfig {
        data_dir: folder.to_owned(),
        local: LocalConfig::new(folder.to_str(), None),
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
    scenario: Scenario,
) {
    let library = match scenario {
        Scenario::Normal => DemoLibrary::of_the_boards(),
        Scenario::Extreme => DemoLibrary::generated(MANY_ARROWS),
        Scenario::Empty => DemoLibrary::empty(),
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
    let stopped = state_of(screens::RUNNING_APP, ArrowState::Ready);
    model.services.arrows.apply_runtime_update(stopped);
}

pub fn put_into_folder(
    model: &AppModel,
    name: &str,
) {
    model.services.library.edit(|tree| {
        let arrows: Vec<Dragged> = tree
            .nodes
            .iter()
            .take(IN_THE_FOLDER)
            .filter_map(arrow_in)
            .collect();
        let folder = tree.next_folder_id();
        tree.add_folder(&folder, name);
        for arrow in &arrows {
            tree.drop_at(arrow, &Landing::Into(folder.clone()));
        }
    });
}

fn arrow_in(node: &TreeNode) -> Option<Dragged> {
    match node {
        TreeNode::Arrow { namespace } => Some(Dragged::Arrow(namespace.clone())),
        TreeNode::Folder(_) => None,
    }
}

pub fn seed(model: &AppModel) {
    let stage = Stage::from_environment();
    screens::seed(model);
    show_stage(model, stage);
    follow_library(model);
    model.home.store().update(|home| {
        home.data = stage.answer(popular::home(), Home::default());
        home.loading = stage == Stage::Loading;
        home.error = stage.error();
    });
}

fn show_stage(
    model: &AppModel,
    stage: Stage,
) {
    match stage {
        Stage::Filled => {
            show_library(model);
            downloads::seed(model);
        }
        Stage::Empty => show(model, &DemoLibrary::empty()),
        Stage::Loading => {}
        Stage::Failed => model.services.arrows.set_catalog_error(),
        Stage::Disconnected => {
            model.services.arrows.set_catalog_error();
            let status = ConnectionStatus::Disconnected;
            model.services.status.set_status(status);
        }
    }
}
