use std::collections::VecDeque;
use std::sync::Arc;

use gpui::{AnyView, App, AppContext, Context, Entity, SharedString};
use quiver_state::arrow_app::ArrowWindowsState;
use quiver_state::console::CoreVersions;
use quiver_state::domain::Home;
use quiver_state::i18n::{Key, Locale, Translator};
use quiver_state::observable::Store;
use quiver_state::queries::Query;
use quiver_state::settings::preferences::{load_remote_control, load_show_self_components};
use quiver_state::settings::RemoteControl;
use quiver_state::shell::{ShellSettings, WindowButtons, WindowTheme};
use quiver_state::sidebar::{HostCrossing, Overview, OverviewEvent};
use quiver_state::theme::NamedArt;
use quiver_ui::{Flight, ToastKind};
use tokio::runtime::Handle;

use super::app_handle::AppHandle;
use super::arrow_opening::AskedDialog;
use super::card_opening::Visit;
use super::history::History;
use super::modals::ModalStack;
use super::route::Route;
use super::toasts::Toast;
use super::{feeds, hosts, shell_state};
use crate::bridge::follow_store;
use crate::services::AppServices;

pub struct AppModel {
    pub services: Arc<AppServices>,
    pub translator: Translator,
    pub history: History,
    pub flight: Flight,
    pub modals: ModalStack,
    pub home: Query<Home>,
    pub core_versions: Store<Option<CoreVersions>>,
    pub shell: ShellSettings,
    pub window_buttons: WindowButtons,
    pub theme: WindowTheme,
    pub(super) page_art: Option<(Route, NamedArt)>,
    pub show_self_components: bool,
    pub remote_control: RemoteControl,
    pub overview: Overview,
    pub crossing: Store<HostCrossing>,
    pub hosting: ArrowWindowsState,
    pub console_open: bool,
    pub(super) toast: Option<Toast>,
    pub(super) asked_dialog: Option<AskedDialog>,
    pub(super) waiting_toasts: VecDeque<(ToastKind, SharedString)>,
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
        let crossing = Store::new(hosts::crossing_on(&services.connections.snapshot()));
        Self {
            services,
            translator: Translator::new(Locale::En),
            history: History::default(),
            flight: Flight::default(),
            modals: ModalStack::default(),
            home,
            core_versions,
            shell,
            window_buttons: WindowButtons::HERE,
            theme,
            page_art: None,
            show_self_components,
            remote_control,
            overview: Overview::Closed,
            crossing,
            hosting: ArrowWindowsState::default(),
            console_open: false,
            toast: None,
            asked_dialog: None,
            waiting_toasts: VecDeque::new(),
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
        hosts::follow_connections(&model, cx);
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
        cx: &mut Context<Self>,
    ) {
        self.asked_dialog = None;
        self.flight.end();
        cx.notify();
    }

    pub fn navigate(
        &mut self,
        route: Route,
        cx: &mut Context<Self>,
    ) {
        self.turn_overview(arrival_at(&route), cx);
        if *self.route() == route {
            return;
        }
        let left = self.opened_card().cloned();
        self.visit(route, cx);
        self.fly_home(left);
    }

    pub(super) fn visit(
        &mut self,
        visit: impl Into<Visit>,
        cx: &mut Context<Self>,
    ) {
        self.history.push(visit);
        self.turned(cx);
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

    pub fn toggle_console(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.set_console_open(!self.console_open, cx);
    }

    pub fn replace(
        &mut self,
        route: Route,
        cx: &mut Context<Self>,
    ) {
        let event = arrival_at(&route);
        let left = self.opened_card().cloned();
        if self.history.replace(route) {
            self.turn_overview(event, cx);
            self.turned(cx);
            self.fly_home(left);
        }
    }

    pub fn back(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let left = self.opened_card().cloned();
        if !self.history.back() {
            return;
        }
        self.turn_overview(OverviewEvent::Navigated, cx);
        self.turned(cx);
        self.fly_home(left);
    }

    pub fn forward(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let left = self.opened_card().cloned();
        if !self.history.forward() {
            return;
        }
        self.turn_overview(OverviewEvent::Navigated, cx);
        self.turned(cx);
        if !matches!(self.route(), Route::Arrow { .. }) {
            self.fly_home(left);
        }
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
}

pub(super) fn arrival_at(route: &Route) -> OverviewEvent {
    match route.is_results() {
        true => OverviewEvent::SearchTyped,
        false => OverviewEvent::Navigated,
    }
}
