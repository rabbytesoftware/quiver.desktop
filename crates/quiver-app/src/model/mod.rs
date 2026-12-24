mod app_handle;
mod app_model;
mod arrow_opening;
mod card_opening;
mod feeds;
mod first_launch;
mod frame;
mod history;
mod host_changes;
mod hosts;
mod modals;
mod named_art;
mod own_window;
mod preferences;
mod route;
mod shell_state;
mod toasts;

use gpui::{AnyView, App, Entity, SharedString};
use tokio::runtime::Handle;

use app_handle::AppHandle;

pub use app_model::AppModel;
pub use arrow_opening::ArrowDialog;
pub use card_opening::{banner_place, OpenedCard};
pub use history::History;
pub use modals::ModalStack;
pub use preferences::{build_indicator, desktop_build};
pub use route::Route;
pub use shell_state::{save_shell, save_theme};
pub use toasts::ToastLifetime;

pub fn app_model(cx: &App) -> Entity<AppModel> {
    cx.global::<AppHandle>().0.clone()
}

pub fn navigate(
    cx: &mut App,
    route: Route,
) {
    app_model(cx).update(cx, |model, cx| model.navigate(route, cx));
}

pub fn open_modal(
    cx: &mut App,
    id: impl Into<SharedString>,
    view: AnyView,
) {
    app_model(cx).update(cx, |model, cx| model.open_modal(id, view, cx));
}

pub fn close_modal(
    cx: &mut App,
    id: &str,
) {
    app_model(cx).update(cx, |model, cx| model.close_modal(id, cx));
}

pub fn handle(cx: &App) -> Handle {
    app_model(cx).read(cx).handle().clone()
}
