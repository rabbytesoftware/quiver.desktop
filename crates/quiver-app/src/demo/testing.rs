#[cfg(unix)]
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{Entity, Global, TestAppContext};
#[cfg(unix)]
use quiver_core_client::LocalConfig;
use tempfile::TempDir;
use tokio::runtime::Runtime;

use crate::model::AppModel;
use crate::services::AppServices;

struct DemoFolder(TempDir);

impl Global for DemoFolder {}

pub fn demo_services(
    runtime: &'static Runtime,
    cx: &mut TestAppContext,
) -> Arc<AppServices> {
    let folder = DemoFolder(TempDir::new().expect("folder"));
    let services = super::services(runtime, folder.0.path()).expect("services");
    cx.update(|cx| cx.set_global(folder));
    services
}

#[cfg(unix)]
pub fn local_socket(cx: &TestAppContext) -> PathBuf {
    let folder = cx.read_global(|folder: &DemoFolder, _| folder.0.path().to_owned());
    let quiver_core_client::LocalHost::Unix(socket) =
        LocalConfig::new(folder.to_str(), None).host().clone();
    socket.into()
}

pub fn demo_app(cx: &mut TestAppContext) -> Entity<AppModel> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let services = demo_services(Box::leak(Box::new(runtime)), cx);
    cx.update(|cx| {
        let app = AppModel::install(cx, services, true);
        super::seed(app.read(cx));
        app
    })
}

pub fn fill_library(
    model: &AppModel,
    count: usize,
) {
    super::show(model, &super::DemoLibrary::generated(count));
    super::follow_library(model);
}
