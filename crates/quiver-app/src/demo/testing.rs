use gpui::{Entity, TestAppContext};

use crate::model::AppModel;

pub fn demo_app(cx: &mut TestAppContext) -> Entity<AppModel> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let services = super::services(Box::leak(Box::new(runtime))).expect("services");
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
