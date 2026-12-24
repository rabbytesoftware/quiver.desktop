use std::sync::Arc;

use gpui::{AnyView, App, AppContext, Context, Entity, SharedString};
use quiver_platform::window::{MAIN_WINDOW, TITLEBAR_ROW};
use quiver_state::arrow_app::ArrowWindowsState;
use quiver_state::console::CoreVersions;
use quiver_state::domain::Home;
use quiver_state::i18n::{Key, Locale, Translator};
use quiver_state::observable::Store;
use quiver_state::queries::Query;
use quiver_state::remote::RemoteOverlays;
use quiver_state::settings::preferences::{load_remote_control, load_show_self_components};
use quiver_state::settings::RemoteControl;
use quiver_state::shell::{ShellSettings, SidebarSide, WindowTheme};
use quiver_state::theme::NamedArt;
use tokio::runtime::Handle;

use super::app_handle::AppHandle;
use super::asked_dialog::AskedDialog;
use super::history::History;
use super::modals::ModalStack;
use super::route::Route;
use super::toast::Toast;
use super::{feeds, shell_state};
use crate::bridge::follow_store;
use crate::services::AppServices;

pub struct AppModel {
    pub services: Arc<AppServices>,
    pub translator: Translator,
    pub history: History,
    pub modals: ModalStack,
    pub home: Query<Home>,
    pub core_versions: Store<Option<CoreVersions>>,
    pub shell: ShellSettings,
    pub theme: WindowTheme,
    pub(super) page_art: Option<(Route, NamedArt)>,
    pub show_self_components: bool,
    pub remote_control: RemoteControl,
    pub hosting: ArrowWindowsState,
    pub console_open: bool,
    pub remote: RemoteOverlays,
    pub(super) toast: Option<Toast>,
    pub(super) asked_dialog: Option<AskedDialog>,
    pub demo: bool,
}

impl AppModel {
    pub fn new(
        services: Arc<AppServices>,
        demo: bool,
    ) -> Self {
        let home = Query::default();
        let core_versions = Store::new(None);
        if !demo {
            feeds::start_home_feed(&services, home.clone());
            feeds::start_versions_feed(&services, core_versions.clone());
        }
        let (shell, theme) = shell_state::load(services.key_value.as_ref());
        let show_self_components = load_show_self_components(services.key_value.as_ref());
        let remote_control = load_remote_control(services.key_value.as_ref());
        Self {
            services,
            translator: Translator::new(Locale::En),
            history: History::default(),
            modals: ModalStack::default(),
            home,
            core_versions,
            shell,
            theme,
            page_art: None,
            show_self_components,
            remote_control,
            hosting: ArrowWindowsState::default(),
            console_open: false,
            remote: RemoteOverlays::default(),
            toast: None,
            asked_dialog: None,
            demo,
        }
    }

    pub fn install(
        cx: &mut App,
        services: Arc<AppServices>,
        demo: bool,
    ) -> Entity<AppModel> {
        let model = cx.new(|cx| {
            let hosts = services.host.store().clone();
            follow_store(cx, &hosts, Self::close_what_another_host_had);
            Self::new(services, demo)
        });
        cx.set_global(AppHandle(model.clone()));
        model
    }

    pub fn route(&self) -> &Route {
        self.history.current()
    }

    pub fn t(
        &self,
        key: Key,
    ) -> String {
        self.translator.t(key)
    }

    pub fn handle(&self) -> &Handle {
        self.services.handle()
    }

    fn turned(
        &mut self,
        has_moved: bool,
        cx: &mut Context<Self>,
    ) {
        if has_moved {
            self.asked_dialog = None;
            cx.notify();
        }
    }

    pub fn navigate(
        &mut self,
        route: Route,
        cx: &mut Context<Self>,
    ) {
        let has_moved = self.history.push(route);
        self.turned(has_moved, cx);
    }

    pub fn set_console_open(
        &mut self,
        open: bool,
        cx: &mut Context<Self>,
    ) {
        if self.console_open != open {
            self.console_open = open;
            cx.notify();
        }
    }

    pub fn replace(
        &mut self,
        route: Route,
        cx: &mut Context<Self>,
    ) {
        let has_moved = self.history.replace(route);
        self.turned(has_moved, cx);
    }

    pub fn back(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let has_moved = self.history.back();
        self.turned(has_moved, cx);
    }

    pub fn forward(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let has_moved = self.history.forward();
        self.turned(has_moved, cx);
    }

    pub fn open_modal(
        &mut self,
        id: impl Into<SharedString>,
        view: AnyView,
        cx: &mut Context<Self>,
    ) {
        self.modals.open(id, view);
        cx.notify();
    }

    pub fn open_modal_of_this_host(
        &mut self,
        id: impl Into<SharedString>,
        view: AnyView,
        cx: &mut Context<Self>,
    ) {
        self.modals.open_on(self.services.host.id(), id, view);
        cx.notify();
    }

    fn close_what_another_host_had(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let host = self.services.host.id();
        if self.modals.close_those_of_other_hosts(&host) {
            cx.notify();
        }
    }

    pub fn close_modal(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
    ) {
        if self.modals.close(id) {
            cx.notify();
        }
    }

    pub fn open_cmd(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if !self.remote.cmd_open {
            self.remote.open_cmd();
            cx.notify();
        }
    }

    pub fn close_cmd(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if self.remote.cmd_open {
            self.remote.close_cmd();
            cx.notify();
        }
    }

    pub fn titlebar_inset(&self) -> f32 {
        inset_for(self.shell.sidebar_side, MAIN_WINDOW.overlay_titlebar())
    }

    pub fn set_sidebar_width(
        &mut self,
        width: f64,
        cx: &mut Context<Self>,
    ) {
        self.shell.commit_width(width);
        shell_state::save_shell(self.services.key_value.as_ref(), &self.shell);
        cx.notify();
    }
}

fn inset_for(
    side: SidebarSide,
    overlay: bool,
) -> f32 {
    match (overlay, side) {
        (true, SidebarSide::Right) => TITLEBAR_ROW,
        _ => 0.,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_clears_the_traffic_lights_only_when_the_sidebar_is_not_under_them() {
        assert_eq!(inset_for(SidebarSide::Right, true), TITLEBAR_ROW);
        assert_eq!(inset_for(SidebarSide::Left, true), 0.);
        assert_eq!(
            inset_for(SidebarSide::Right, false),
            0.,
            "no overlay title bar, no lights to clear"
        );
    }
}
