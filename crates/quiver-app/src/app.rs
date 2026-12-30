use std::sync::Arc;

use gpui::{AnyWindowHandle, App, Application, Entity, Window};
use quiver_platform::placement::space_of;
use quiver_state::settings::RemoteControl;
use quiver_state::theme::ThemeMode;
use tokio::sync::mpsc::UnboundedReceiver;

use crate::arrow_windows::{host_arrows, OwnWindows, OwnWindowsDeps};
use crate::demo::{put_into_folder, route, Opening};
use crate::instance::{come_when_called, Call};
use crate::model::AppModel;
use crate::services::motion;
use crate::services::native_alert::NativeAlert;
use crate::services::system_menu::NativeMenu;
use crate::services::AppServices;
use crate::shell::PointerWatch;
#[cfg(windows)]
use crate::window::{follow_the_glass, Win32Windows};
use crate::window::{open_main_window, open_the_window_menu_by_key, Behind, ScreenSpaces};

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
            cx.on_app_quit(|_| async { log::logger().flush() }).detach();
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
    quiver_ui::install_alert(cx, NativeAlert);
    ScreenSpaces::install(cx, space_of);
    #[cfg(windows)]
    Win32Windows::install(cx);
    if cfg!(windows) {
        PointerWatch::install(cx, Window::is_window_hovered);
        open_the_window_menu_by_key(cx);
    }
    if model.read(cx).demo {
        model.update(cx, |model, _| wear_environment(model));
    }
    if let Some(pages) = model.read(cx).services.pages.clone() {
        pages.start(cx);
    }
    motion::follow_the_system(cx);
    #[cfg(windows)]
    follow_the_glass(cx);
    cx.activate(true);
    let main = open_windows(model, cx);
    if model.read(cx).demo {
        show_the_route_asked_for(model, cx);
        show_what_is_asked_for(model, main, cx);
    }
}

fn open_windows(
    model: &Entity<AppModel>,
    cx: &mut App,
) -> Option<AnyWindowHandle> {
    let backing = Behind::install(cx);
    let main = open_main_window(cx, backing);
    OwnWindows::install(OwnWindowsDeps::of(model, cx), cx);
    host_arrows(model, cx);
    model.update(cx, |model, cx| {
        model.tell_what_was_unreadable(cx);
        model.tell_every_unsaved_edit(cx);
    });
    #[cfg(feature = "e2e-bridge")]
    if let Some(window) = main {
        crate::e2e_bridge::attach(cx, window, model);
    }
    main
}

fn show_what_is_asked_for(
    model: &Entity<AppModel>,
    main: Option<AnyWindowHandle>,
    cx: &mut App,
) {
    if let Some((opening, main)) = Opening::from_environment().zip(main) {
        opening.show(model, main, cx);
    }
}

fn show_the_route_asked_for(
    model: &Entity<AppModel>,
    cx: &mut App,
) {
    let Some(route) = route::from_environment() else {
        return;
    };
    let dialog = route::dialog_from_environment();
    model.update(cx, |model, cx| {
        model.navigate(route.clone(), cx);
        if let Some(arrow) = route.arrow_namespace().filter(|_| dialog.is_some()) {
            model.open_arrow(arrow, dialog, cx);
        }
    });
}

fn wear_environment(model: &mut AppModel) {
    if let Some(scheme) = route::scheme_from_environment() {
        model.theme.choice.mode = ThemeMode::Manual;
        model.theme.choice.manual.scheme = scheme;
    }
    if route::asks_for_first_launch() {
        model.begin_first_launch();
    }
    if route::asks_for_hosts() {
        model.remote_control = RemoteControl::On;
    }
    if let Some(name) = route::folder_from_environment() {
        put_into_folder(model, &name);
    }
    let Some((side, width)) = route::sidebar_from_environment() else {
        return;
    };
    model.shell.set_side(side);
    if let Some(width) = width {
        model.shell.commit_width(width);
    }
}
