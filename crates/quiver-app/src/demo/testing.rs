mod demo_runtime;
mod test_waker;

use std::sync::Arc;

use gpui::{Entity, Global, TestAppContext};
use tempfile::TempDir;

use self::demo_runtime::DemoRuntime;
pub use self::test_waker::TestWaker;
use crate::model::AppModel;
use crate::services::AppServices;

struct DemoFolder(TempDir);

impl Global for DemoFolder {}

pub fn demo_services(cx: &mut TestAppContext) -> Arc<AppServices> {
    let waker = TestWaker::default();
    let runtime = DemoRuntime::new(waker.clone());
    let folder = DemoFolder(TempDir::new().expect("folder"));
    let services = super::services(runtime.get(), folder.0.path()).expect("services");
    cx.on_quit(move || drop(runtime));
    cx.update(|cx| {
        cx.set_global(folder);
        cx.set_global(waker);
    });
    services
}

pub fn demo_app(cx: &mut TestAppContext) -> Entity<AppModel> {
    let services = demo_services(cx);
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
