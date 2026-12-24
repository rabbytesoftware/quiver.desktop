//! Starts the GPUI application around [`AppServices`].

use std::sync::Arc;

use gpui::Application;

use crate::model::AppModel;
use crate::services::AppServices;
use crate::window::open_main_window;

pub fn run(
    services: Arc<AppServices>,
    demo: bool,
    seed: Option<fn(&AppModel)>,
) {
    let _runtime = services.handle().clone();
    let _in_runtime = _runtime.enter();
    let http = crate::services::http::ReqwestHttp::new(services.handle().clone());
    Application::new().with_http_client(http).run(move |cx| {
        crate::fonts::load(cx);
        crate::menu::install(cx);
        let model = AppModel::install(cx, services, demo);
        if let Some(theme) = demo
            .then(crate::demo::route::theme_from_environment)
            .flatten()
        {
            model.update(cx, |m, _| m.theme = theme);
        }
        if let Some((side, width)) = demo
            .then(crate::demo::route::sidebar_from_environment)
            .flatten()
        {
            model.update(cx, |m, _| {
                m.shell.set_side(side);
                if let Some(width) = width {
                    m.shell.commit_width(width);
                }
            });
        }
        if let Some(seed) = seed {
            seed(model.read(cx));
        }
        let pages = model.read(cx).services.pages.clone();
        if let Some(pages) = pages {
            pages.start(cx);
        }
        cx.activate(true);
        let _window = open_main_window(cx);
        #[cfg(feature = "e2e-bridge")]
        if let Some(window) = _window {
            crate::e2e_bridge::attach(cx, window, &model);
        }
        if demo {
            if let Some(route) = crate::demo::route::from_environment() {
                model.update(cx, |m, cx| m.navigate(route, cx));
            }
        }
    });
}
