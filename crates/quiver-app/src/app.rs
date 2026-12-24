//! Starts the GPUI application around [`AppServices`].

use std::sync::Arc;

use gpui::Application;
use quiver_state::theme::ThemeMode;

use crate::model::AppModel;
use crate::services::AppServices;
use crate::window::open_main_window;

/// Runs the app until the main window closes. `seed` fills the stores after the model exists
/// (`--demo` uses it); a real run passes `None`.
pub fn run(
    services: Arc<AppServices>,
    demo: bool,
    seed: Option<fn(&AppModel)>,
) {
    // Defence in depth: the UI thread is not a runtime thread, so a bare `tokio::spawn` reached from
    // a view would panic with "no reactor running". The call sites pass handles explicitly; this
    // keeps one forgotten site from taking the app down.
    let _runtime = services.handle().clone();
    let _in_runtime = _runtime.enter();
    // Remote images (arrow icons, banners, README images) need a client; GPUI has none of its own.
    let http = crate::services::http::ReqwestHttp::new(services.handle().clone());
    Application::new()
        .with_assets(quiver_ui::assets())
        .with_http_client(http)
        .run(move |cx| {
            crate::fonts::load(cx);
            crate::menu::install(cx);
            quiver_ui::install_menu(cx, crate::services::system_menu::NativeMenu);
            let model = AppModel::install(cx, services, demo);
            if demo {
                model.update(cx, |model, _| wear_environment(model));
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
            let route = demo.then(crate::demo::route::from_environment);
            if let Some(route) = route.flatten() {
                model.update(cx, |m, cx| m.navigate(route, cx));
            }
        });
}

fn wear_environment(model: &mut AppModel) {
    if let Some(scheme) = crate::demo::route::scheme_from_environment() {
        model.theme.choice.mode = ThemeMode::Manual;
        model.theme.choice.manual.scheme = scheme;
    }
    let Some((side, width)) = crate::demo::route::sidebar_from_environment() else {
        return;
    };
    model.shell.set_side(side);
    if let Some(width) = width {
        model.shell.set_width(width);
    }
}
