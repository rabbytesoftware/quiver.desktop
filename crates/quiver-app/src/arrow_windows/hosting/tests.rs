use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{AnyWindowHandle, TestAppContext, VisualTestContext};
use quiver_arrow_host::{HostToWindow, WindowToHost};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_state::domain::{
    ActiveRun, ArrowState, ArrowSurface, ConnectionStatus, RuntimeUpdate, SurfaceMode,
};
use quiver_state::persistence::ArrowCatalogRecord;
use quiver_theme::gradient::Backing;
use tokio::runtime::{EnterGuard, Handle};

use super::super::testing::{fake_windows, FakeLauncher};
use super::super::window_header::{DETAILS, STOP};
use super::super::OwnWindowsDeps;
use super::*;
use crate::model::Route;
use crate::services::{ArrowWindows, ParentHandle};
use crate::views::alert_in_hand::AlertInHand;
use crate::views::consent::{CONFIRM, CONSENT_MODAL};
use crate::views::starting::testing::{
    core_app, press, wait_for, ModalsOf, GAME, START_GAME, STOP_GAME,
};

const A_TOAST: Duration = Duration::from_millis(2600);

struct Setup {
    app: Entity<AppModel>,
    core: FakeCoreApi,
    windows: ArrowWindows,
    launcher: Arc<FakeLauncher>,
}

impl Setup {
    fn new(cx: &mut TestAppContext) -> Self {
        let (app, core) = core_app(cx);
        let (windows, launcher) = fake_windows();
        cx.update(|cx| {
            let services = &app.read(cx).services;
            services.arrows.set_catalog(&[ArrowCatalogRecord {
                namespace: GAME.into(),
                name: "Game".into(),
                ..ArrowCatalogRecord::default()
            }]);
            services.status.set_status(ConnectionStatus::Ready);
            let deps = OwnWindowsDeps {
                windows: windows.clone(),
                expect_window: Rc::new(|| Box::new(|_| Some(ParentHandle::nowhere()))),
                ..OwnWindowsDeps::of(&app, Backing::Opaque, cx)
            };
            OwnWindows::install(deps, cx);
            host_arrows(&app, cx);
        });
        Self {
            app,
            core,
            windows,
            launcher,
        }
    }

    fn runtime(
        &self,
        cx: &TestAppContext,
    ) -> Handle {
        self.app.read_with(cx, |model, _| model.handle().clone())
    }

    fn becomes(
        &self,
        state: ArrowState,
        surface: Option<bool>,
        cx: &mut TestAppContext,
    ) {
        let runtime = self.runtime(cx);
        let _in_runtime: EnterGuard = runtime.enter();
        self.app.read_with(cx, |model, _| {
            model.services.arrows.apply_runtime_update(RuntimeUpdate {
                namespace: GAME.into(),
                state,
                active_run: surface.map(run_with),
                ..RuntimeUpdate::default()
            });
        });
        cx.run_until_parked();
    }

    fn ask(
        &self,
        action: Action,
        cx: &mut TestAppContext,
    ) {
        self.app.update(cx, |model, cx| {
            let request = StartRequest::new("local", GAME, action);
            model.hosting.start_asked(&request, None);
            cx.notify();
        });
        cx.run_until_parked();
    }

    fn open_own_window(
        &self,
        cx: &mut TestAppContext,
    ) {
        let runtime = self.runtime(cx);
        let _in_runtime: EnterGuard = runtime.enter();
        self.app
            .update(cx, |model, cx| model.open_own_window(GAME, cx));
        cx.run_until_parked();
    }

    fn opened(cx: &mut TestAppContext) -> (Self, AnyWindowHandle) {
        let setup = Self::new(cx);
        setup.ask(Action::Start, cx);
        setup.becomes(ArrowState::Running, Some(true), cx);
        let window = own_window(cx).unwrap();
        (setup, window)
    }

    fn stops(&self) -> usize {
        self.core.calls_to(Method::Post, STOP_GAME)
    }
}

fn run_with(is_ready: bool) -> ActiveRun {
    ActiveRun {
        method: "execute".into(),
        surface: Some(ArrowSurface {
            mode: SurfaceMode::Listen,
            path: "/".into(),
            ready: is_ready,
        }),
        ..ActiveRun::default()
    }
}

fn own_window(cx: &mut TestAppContext) -> Option<AnyWindowHandle> {
    cx.read(|cx| {
        let open = &cx.global::<OwnWindows>().open;
        open.get(GAME).map(|own| own.window)
    })
}

#[gpui::test]
async fn an_allowed_start_opens_the_window_once_the_interface_answers(cx: &mut TestAppContext) {
    let setup = Setup::new(cx);
    cx.update(|cx| starting::act(&setup.app, GAME, Action::Start, cx));
    wait_for(&setup.app, cx, |model| model.modals.is_open(CONSENT_MODAL)).await;
    let shown = setup.app.clone();
    let (_, window) = cx.add_window_view(move |_, _| ModalsOf(shown));
    window.run_until_parked();
    press(window, CONFIRM);
    setup.core.wait_call(Method::Post, START_GAME).await;

    setup.becomes(ArrowState::Running, Some(false), window);
    assert!(own_window(window).is_none());
    setup.becomes(ArrowState::Running, Some(true), window);
    assert!(own_window(window).is_some());
}

#[gpui::test]
async fn stop_in_the_window_closes_it_and_stops_the_arrow(cx: &mut TestAppContext) {
    let (setup, window) = Setup::opened(cx);
    let mut shown = VisualTestContext::from_window(window, cx);
    shown.run_until_parked();
    press(&mut shown, STOP);
    setup.core.wait_call(Method::Post, STOP_GAME).await;
    assert!(own_window(cx).is_none());
    assert!(cx.windows().is_empty());
}

#[gpui::test]
fn a_running_arrow_is_opened_in_its_own_window_and_then_brought_forward(cx: &mut TestAppContext) {
    let setup = Setup::new(cx);
    setup.becomes(ArrowState::Running, Some(true), cx);
    assert!(own_window(cx).is_none());
    setup.open_own_window(cx);
    let window = own_window(cx);
    assert!(window.is_some());

    let main = AnyWindowHandle::from(cx.add_window(|_, _| gpui::Empty));
    main.update(cx, |_, window, _| window.activate_window())
        .unwrap();
    assert!(cx.update(|cx| cx.active_window()) == Some(main));
    setup.open_own_window(cx);
    assert!(own_window(cx) == window);
    assert!(cx.update(|cx| cx.active_window()) == window);
    let route = setup.app.read_with(cx, |model, _| model.route().clone());
    assert_eq!(route, Route::Home);
}

#[gpui::test]
fn details_shows_the_arrows_page_and_leaves_the_window_open(cx: &mut TestAppContext) {
    let (setup, window) = Setup::opened(cx);
    let mut shown = VisualTestContext::from_window(window, cx);
    shown.run_until_parked();
    press(&mut shown, DETAILS);
    let route = setup.app.read_with(cx, |model, _| model.route().clone());
    assert_eq!(route, Route::arrow(GAME));
    assert!(own_window(cx) == Some(window));
}

#[gpui::test]
fn an_arrow_that_stops_by_itself_closes_its_window(cx: &mut TestAppContext) {
    let (setup, _) = Setup::opened(cx);
    setup.becomes(ArrowState::Ready, None, cx);
    assert!(cx.windows().is_empty());
    assert_eq!(setup.stops(), 0);
}

#[gpui::test]
fn a_restart_keeps_the_window_and_loads_its_page_again(cx: &mut TestAppContext) {
    let (setup, window) = Setup::opened(cx);
    setup.ask(Action::Restart, cx);
    setup.launcher.told();
    setup.becomes(ArrowState::Stopping, None, cx);
    setup.becomes(ArrowState::Running, Some(false), cx);
    assert!(!setup.launcher.told().contains(&HostToWindow::Reload));

    setup.becomes(ArrowState::Running, Some(true), cx);
    assert!(setup.launcher.told().contains(&HostToWindow::Reload));
    assert!(own_window(cx) == Some(window));
    assert_eq!(setup.stops(), 0);
}

#[gpui::test]
async fn a_page_that_cannot_be_made_is_told_and_stops_nothing(cx: &mut TestAppContext) {
    let (setup, _) = Setup::opened(cx);
    let mut events = setup.windows.subscribe();
    setup.launcher.page_says(WindowToHost::Failed);
    events.recv().await.unwrap();
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
    assert_eq!(setup.stops(), 0);
    setup.app.read_with(cx, |model, _| {
        let line = "Couldn't open the window of Game";
        assert_eq!(model.toast(), Some((ToastKind::Error, line.into())));
        assert!(model.hosting.is_empty());
    });
}

#[gpui::test]
async fn a_file_a_page_could_not_save_is_told_in_its_window(cx: &mut TestAppContext) {
    let (setup, _) = Setup::opened(cx);
    let alert = cx.update(AlertInHand::install);
    let mut events = setup.windows.subscribe();
    let name = "a.txt".to_owned();
    setup.launcher.page_says(WindowToHost::NotSaved { name });
    events.recv().await.unwrap();
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 1);
    let notice = AlertNotice {
        line: "Couldn't save a.txt".into(),
        agree: "OK".into(),
    };
    assert_eq!(alert.notice(), Some(notice));
    assert_eq!(setup.app.read_with(cx, |model, _| model.toast()), None);

    cx.update(|cx| OwnWindows::close(cx, GAME));
    let name = "b.txt".to_owned();
    cx.update(|cx| OwnWindows::not_saved(GAME, name, cx));
    for line in ["Couldn't save a.txt", "Couldn't save b.txt"] {
        let toast = setup.app.read_with(cx, |model, _| model.toast());
        assert_eq!(toast, Some((ToastKind::Error, line.into())));
        cx.executor().advance_clock(A_TOAST);
        cx.run_until_parked();
    }
}

#[gpui::test]
fn no_more_unsaved_files_than_the_limit_wait_for_a_toast(cx: &mut TestAppContext) {
    let setup = Setup::new(cx);
    let count_after = |file: usize, cx: &mut TestAppContext| {
        cx.update(|cx| not_saved(&setup.app, &file.to_string(), cx));
        setup.app.read_with(cx, |model, _| model.toasts_waiting())
    };
    let counts: Vec<_> = (1..=MOST_TOASTS_WAITING + 1)
        .map(|file| count_after(file, cx))
        .collect();
    let wanted: Vec<_> = (1..=MOST_TOASTS_WAITING)
        .chain([MOST_TOASTS_WAITING])
        .collect();
    assert_eq!(counts, wanted);
}
