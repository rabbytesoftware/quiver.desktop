mod demo_runtime;
mod test_waker;

#[cfg(unix)]
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{Entity, Global, TestAppContext};
#[cfg(unix)]
use quiver_core_client::LocalConfig;
use tempfile::TempDir;
use tokio::runtime::Builder;

use self::demo_runtime::DemoRuntime;
pub use self::test_waker::TestWaker;
use crate::model::AppModel;
use crate::services::AppServices;

struct DemoFolder(TempDir);

impl Global for DemoFolder {}

pub async fn demo_services(cx: &mut TestAppContext) -> Arc<AppServices> {
    demo_services_on(Builder::new_multi_thread(), cx).await
}

pub async fn demo_services_on(
    builder: Builder,
    cx: &mut TestAppContext,
) -> Arc<AppServices> {
    let runtime = DemoRuntime::new(builder, cx.update(TestWaker::of));
    let folder = DemoFolder(TempDir::new().expect("folder"));
    let services = super::services(runtime.get(), folder.0.path()).expect("services");
    cx.on_quit(move || drop(runtime));
    cx.update(|cx| cx.set_global(folder));
    cx.update(TestWaker::of).learn().await;
    services
}

#[cfg(unix)]
pub fn local_socket(cx: &TestAppContext) -> PathBuf {
    let folder = cx.read_global(|folder: &DemoFolder, _| folder.0.path().to_owned());
    let quiver_core_client::LocalHost::Unix(socket) =
        LocalConfig::new(folder.to_str(), None).host().clone();
    socket.into()
}

pub async fn demo_app(cx: &mut TestAppContext) -> Entity<AppModel> {
    let services = demo_services(cx).await;
    cx.update(|cx| {
        let app = AppModel::install(cx, services, true);
        super::seed(app.read(cx));
        app
    })
}

pub fn add_extensions(model: &AppModel) {
    let extensions = super::DemoLibrary::at_rest(super::extensions::records());
    super::show(model, &super::DemoLibrary::of_the_boards().and(extensions));
}

pub fn fill_library(
    model: &AppModel,
    count: usize,
) {
    super::show(model, &super::DemoLibrary::generated(count));
    super::follow_library(model);
}
