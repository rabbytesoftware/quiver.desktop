use std::sync::Arc;

use gpui::{App, Application, Entity};
use quiver_state::theme::ThemeMode;
use tokio::sync::mpsc::UnboundedReceiver;

use crate::arrow_windows::{host_arrows, OwnWindows, OwnWindowsDeps};
use crate::demo::route;
use crate::instance::{come_when_called, Call};
use crate::model::AppModel;
use crate::services::system_menu::NativeMenu;
use crate::services::AppServices;
use crate::window::{backing, open_main_window};

pub fn run(
    services: Arc<AppServices>,
    demo: bool,
    seed: Option<fn(&AppModel)>,
    calls: Option<UnboundedReceiver<Call>>,
) {
    let runtime = services.handle().clone();
    let _in_runtime = runtime.enter();
    let _returns = services.watch_returns();
    let http = crate::services::http::ReqwestHttp::new(runtime.clone());
    Application::new()
        .with_assets(quiver_ui::assets())
        .with_http_client(http)
        .run(move |cx| {
            let model = AppModel::install(cx, services, demo);
            if let Some(seed) = seed {
                seed(model.read(cx));
            }
            launch(&model, cx);
            if let Some(calls) = calls {
                come_when_called(calls, cx);
            }
        });
}

fn launch(
    model: &Entity<AppModel>,
    cx: &mut App,
) {
    crate::fonts::load(cx);
    crate::menu::install(cx);
    quiver_ui::install_menu(cx, NativeMenu);
    if model.read(cx).demo {
        model.update(cx, |model, _| wear_environment(model));
    }
    if let Some(pages) = model.read(cx).services.pages.clone() {
        pages.start(cx);
    }
    cx.activate(true);
    open_windows(model, cx);
    if model.read(cx).demo {
        show_the_route_asked_for(model, cx);
    }
}

fn open_windows(
    model: &Entity<AppModel>,
    cx: &mut App,
) {
    let backing = backing();
    let _window = open_main_window(cx, backing);
    OwnWindows::install(OwnWindowsDeps::of(model, backing, cx), cx);
    host_arrows(model, cx);
    #[cfg(feature = "e2e-bridge")]
    if let Some(window) = _window {
        crate::e2e_bridge::attach(cx, window, model);
    }
}

fn show_the_route_asked_for(
    model: &Entity<AppModel>,
    cx: &mut App,
) {
    if let Some(route) = route::from_environment() {
        model.update(cx, |model, cx| model.navigate(route, cx));
    }
}

fn wear_environment(model: &mut AppModel) {
    if let Some(scheme) = route::scheme_from_environment() {
        model.theme.choice.mode = ThemeMode::Manual;
        model.theme.choice.manual.scheme = scheme;
    }
    let Some((side, width)) = route::sidebar_from_environment() else {
        return;
    };
    model.shell.set_side(side);
    if let Some(width) = width {
        model.shell.commit_width(width);
    }
}
