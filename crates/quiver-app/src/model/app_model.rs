use std::collections::VecDeque;
use std::sync::Arc;

use gpui::{AnyView, App, AppContext, Context, Entity, ScrollHandle, SharedString, Task};
use quiver_state::arrow_app::ArrowWindowsState;
use quiver_state::console::CoreVersions;
use quiver_state::domain::{ConnectionStatus, Home};
use quiver_state::first_launch::{CardPointer, FirstLaunch};
use quiver_state::i18n::{Key, Locale, Translator};
use quiver_state::library::placement::AwaitedLandings;
use quiver_state::observable::Store;
use quiver_state::queries::Query;
use quiver_state::refused::WaitingRefusals;
use quiver_state::settings::preferences::{
    load_lists_unfit, load_remote_control, load_show_self_components,
};
use quiver_state::settings::RemoteControl;
use quiver_state::shell::{ShellSettings, WindowButtons, WindowTheme};
use quiver_state::sidebar::{HostCrossing, Overview, OverviewEvent};
use quiver_state::theme::NamedArt;
use quiver_ui::{Flight, ToastKind};
use tokio::runtime::Handle;
use tokio::sync::{oneshot, Semaphore};

use super::app_handle::AppHandle;
use super::arrow_opening::AskedDialog;
use super::card_opening::Visit;
use super::history::History;
use super::modals::ModalStack;
use super::route::Route;
use super::{feeds, first_launch, hosts, shell_state};
use crate::bridge::follow_store;
use crate::services::AppServices;

const REMOVALS_ASKED_AT_ONCE: usize = 1;

pub struct AppModel {
    pub services: Arc<AppServices>,
    pub translator: Translator,
    pub history: History,
    pub flight: Flight,
    pub page_scroll: ScrollHandle,
    pub modals: ModalStack,
    pub home: Query<Home>,
    pub core_versions: Store<Option<CoreVersions>>,
    pub shell: ShellSettings,
    pub window_buttons: WindowButtons,
    pub theme: WindowTheme,
    pub(super) page_art: Option<(Route, NamedArt)>,
    pub show_self_components: bool,
    pub(super) lists_unfit: bool,
    pub remote_control: RemoteControl,
    pub overview: Overview,
    pub crossing: Store<HostCrossing>,
    pub(super) host_asked: Option<oneshot::Receiver<()>>,
    pub hosting: ArrowWindowsState,
    pub landings: AwaitedLandings,
    pub removal_turns: Arc<Semaphore>,
    pub console_open: bool,
    pub(super) passing_toast: Option<(ToastKind, SharedString)>,
    pub(super) asked_dialog: Option<AskedDialog>,
    pub(super) unsaved_files: VecDeque<SharedString>,
    pub(super) end_of_toast: Option<Task<()>>,
    pub(super) pinned_toasts: VecDeque<(ToastKind, SharedString)>,
    pub(super) refusals: WaitingRefusals,
    pub(super) has_a_window_for_refusals: bool,
    pub first_launch: FirstLaunch,
    pub card_pointer: CardPointer,
    pub(super) install_step: Option<Task<()>>,
    pub demo: bool,
}

impl AppModel {
    pub fn new(
        services: Arc<AppServices>,
        demo: bool,
    ) -> Self {
        let first_launch = match demo {
            true => FirstLaunch::Over,
            false => FirstLaunch::load(services.key_value.as_ref(), services.data_folder),
        };
        let history = match first_launch.is_over() {
            true => History::default(),
            false => History::from(Route::FirstLaunch),
        };
        if !first_launch.is_over() {
            first_launch::save_begun(&services);
        }
        let home = Query::default();
        let core_versions = Store::new(None);
        if !demo {
            feeds::start_home_feed(&services, home.clone());
            feeds::start_versions_feed(&services, core_versions.clone());
        }
        let (shell, theme) = shell_state::load(services.key_value.as_ref());
        let show_self_components = load_show_self_components(services.key_value.as_ref());
        let lists_unfit = load_lists_unfit(services.key_value.as_ref());
        let remote_control = load_remote_control(services.key_value.as_ref());
        let crossing = Store::new(hosts::crossing_on(&services.connections.snapshot()));
        Self {
            services,
            translator: Translator::new(Locale::En),
            history,
            flight: Flight::default(),
            page_scroll: ScrollHandle::new(),
            modals: ModalStack::default(),
            home,
            core_versions,
            shell,
            window_buttons: WindowButtons::HERE,
            theme,
            page_art: None,
            show_self_components,
            lists_unfit,
            remote_control,
            overview: Overview::Closed,
            crossing,
            host_asked: None,
            hosting: ArrowWindowsState::default(),
            landings: AwaitedLandings::default(),
            removal_turns: Arc::new(Semaphore::new(REMOVALS_ASKED_AT_ONCE)),
            console_open: false,
            passing_toast: None,
            asked_dialog: None,
            unsaved_files: VecDeque::new(),
            end_of_toast: None,
            pinned_toasts: VecDeque::new(),
            refusals: WaitingRefusals::default(),
            has_a_window_for_refusals: false,
            first_launch,
            card_pointer: CardPointer::Away,
            install_step: None,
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

    pub fn is_core_missing_on_the_page(&self) -> bool {
        self.route().needs_core() && self.services.status.status() == ConnectionStatus::Disconnected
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

    fn turned_from(
        &mut self,
        left: &Route,
        cx: &mut Context<Self>,
    ) {
        self.asked_dialog = None;
        self.card_pointer = CardPointer::Away;
        self.flight.end();
        self.fly_home(left);
        cx.notify();
    }

    pub fn navigate(
        &mut self,
        route: Route,
        cx: &mut Context<Self>,
    ) {
        if !self.is_open_to(&route) {
            return;
        }
        self.turn_overview(arrival_at(&route), cx);
        if *self.route() == route {
            return;
        }
        self.visit(route, cx);
    }

    pub(super) fn visit(
        &mut self,
        visit: impl Into<Visit>,
        cx: &mut Context<Self>,
    ) {
        let left = self.route().clone();
        self.history.push(visit);
        self.turned_from(&left, cx);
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
        if !self.first_launch.is_over() {
            return;
        }
        self.set_console_open(!self.console_open, cx);
    }

    pub fn replace(
        &mut self,
        route: Route,
        cx: &mut Context<Self>,
    ) {
        let event = arrival_at(&route);
        let left = self.route().clone();
        if self.history.replace(route) {
            self.turn_overview(event, cx);
            self.turned_from(&left, cx);
        }
    }

    pub fn back(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let left = self.route().clone();
        if !self.history.back() {
            return;
        }
        self.turn_overview(OverviewEvent::Navigated, cx);
        self.turned_from(&left, cx);
    }

    pub fn forward(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let left = self.route().clone();
        if !self.history.forward() {
            return;
        }
        self.turn_overview(OverviewEvent::Navigated, cx);
        self.turned_from(&left, cx);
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
