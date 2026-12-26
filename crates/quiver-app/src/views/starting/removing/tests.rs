use std::sync::Arc;

use gpui::{Empty, TestAppContext, VisualTestContext};
use quiver_state::arrow_details::tries::TryFailure;
use quiver_state::core_api::{ApiResult, Method};
use quiver_state::domain::{ArrowState, ConnectionStatus, RuntimeUpdate, LOCAL_CONNECTION_ID};
use quiver_state::library::placement::{AwaitedLanding, Landing};
use quiver_state::library::tree::TreeNode;
use quiver_ui::AlertAnswer;
use tokio::sync::{mpsc, Notify};

use super::*;
use crate::model::Route;
use crate::views::alert_in_hand::AlertInHand;
use crate::views::starting::testing::{
    core_app, is_not_installed, keep, wait_for, GAME, GAME_PATH, UNINSTALL_GAME,
};

#[gpui::test]
async fn uninstalling_is_sent_for_an_arrow_without_extensions(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    let (_, window) = cx.add_window_view(|_, _| Empty);
    window.update(|window, cx| {
        let from = AskedFrom::page_of(app.read(cx));
        remove_from(&app, GAME, Kind::Uninstall, from, window, cx);
    });
    core.wait_call(Method::Post, UNINSTALL_GAME).await;
}

#[gpui::test]
async fn a_removal_core_refuses_opens_the_page_of_the_arrow(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    is_not_installed(&core);
    let page = Route::arrow(GAME);
    let refusal = TryFailure::Refused("another arrow needs it".into());
    for (kind, method, path) in [
        (Kind::Uninstall, Method::Post, UNINSTALL_GAME),
        (Kind::RemoveFromLibrary, Method::Delete, GAME_PATH),
    ] {
        core.route_error(method, path, 422, "another arrow needs it");
        app.update(cx, |model, cx| model.navigate(Route::Home, cx));
        app.update(cx, |model, cx| {
            Removal::new(model, GAME, kind, AskedFrom::page_of(model)).go(model, cx);
        });
        wait_for(&app, cx, |model| model.route() == &page).await;
        app.read_with(cx, |model, _| {
            let failed = model.services.starts.tries().failed("local", GAME);
            let failure = failed.map(|failed| failed.failure);
            assert_eq!(failure.as_ref(), Some(&refusal), "{path}");
        });
    }
}

#[gpui::test]
async fn another_host_is_named_as_the_reason_before_a_core_that_is_away(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    app.update(cx, |model, cx| {
        model
            .services
            .status
            .set_status(ConnectionStatus::Disconnected);
        let removal = Removal {
            host: "another".into(),
            ..Removal::new(model, GAME, Kind::Uninstall, AskedFrom::page_of(model))
        };
        let line = Tried::Uninstall.failed_line(&removal.name, &model.translator);
        let told = Params::new().with("line", line);
        let told = model.translator.t_with(ANOTHER_HOST, &told);
        removal.go(model, cx);
        assert_eq!(model.toast(), Some((ToastKind::Error, told.into())));
    });
    assert_eq!(core.calls_to(Method::Post, UNINSTALL_GAME), 0);
}

#[gpui::test]
async fn what_a_host_refused_opens_nothing_once_another_is_shown(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    app.update(cx, |model, cx| {
        let refused = TryEnd::Failed(TryFailure::Refused("no".into()));
        let removal = Removal {
            host: "another".into(),
            ..Removal::new(model, GAME, Kind::Uninstall, AskedFrom::page_of(model))
        };
        removal.ended(1, model, refused, cx);
        assert_eq!(model.route(), &Route::Home);
    });
}

fn rows_after_landing(model: &mut AppModel) -> Vec<TreeNode> {
    let services = &model.services;
    model
        .landings
        .land(LOCAL_CONNECTION_ID, &services.arrows, &services.library);
    services.library.store().snapshot().nodes
}

#[gpui::test]
async fn a_removal_forgets_the_place_that_still_waits(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    for kind in [Kind::Uninstall, Kind::RemoveFromLibrary] {
        app.update(cx, |model, cx| {
            model.services.arrows.reset();
            keep(model, &[(GAME, None)]);
            let library = &model.services.library;
            library.enter(LOCAL_CONNECTION_ID);
            library.edit(|tree| tree.nodes = vec![TreeNode::arrow("a"), TreeNode::arrow(GAME)]);
            let before = library.store().snapshot().nodes;
            model.landings.expect(AwaitedLanding {
                host: LOCAL_CONNECTION_ID.into(),
                arrow: GAME.into(),
                landing: Landing::Before("a".into()),
                asked_after_read: 0,
            });
            Removal::new(model, GAME, kind, AskedFrom::page_of(model)).go(model, cx);
            assert_eq!(rows_after_landing(model), before, "{kind:?}");
        });
    }
}

#[gpui::test]
async fn a_row_in_other_capitals_is_still_found(cx: &mut TestAppContext) {
    let alert = cx.update(AlertInHand::install);
    let (app, core) = core_app(cx).await;
    app.update(cx, |model, _| keep(model, &[(GAME, None)]));
    let detail = ArrowDetail {
        namespace: "GitHub.com/Acme/Game@stable".into(),
        state: ArrowState::Ready,
        user_installed: true,
        ..ArrowDetail::default()
    };
    let (_, window) = cx.add_window_view(|_, _| Empty);
    window.update(|window, cx| {
        let from = AskedFrom::page_of(app.read(cx));
        let asked = RemovalAsked {
            detail,
            kind: Kind::Uninstall,
            from,
        };
        ask_and_remove(&app, move |_| Some(asked), window, cx).detach();
    });
    let title = alert.question().map(|asked| asked.title);
    assert_eq!(title, Some("Uninstall game?".into()));
    alert.answer(AlertAnswer::Go, window);
    core.wait_call(Method::Post, UNINSTALL_GAME).await;
}

const NO_CONTENT: u16 = 204;
const ACCEPTED: u16 = 202;

fn turns(
    app: &Entity<AppModel>,
    state: ArrowState,
    cx: &TestAppContext,
) {
    app.read_with(cx, |model, _| {
        model.services.arrows.apply_runtime_update(RuntimeUpdate {
            namespace: GAME.into(),
            state,
            ..RuntimeUpdate::default()
        });
    });
}

fn press(
    app: &Entity<AppModel>,
    kind: Kind,
    window: &mut VisualTestContext,
) {
    window.update(|window, cx| {
        let from = AskedFrom::page_of(app.read(cx));
        remove_from(app, GAME, kind, from, window, cx);
    });
}

#[gpui::test]
async fn a_bare_name_in_other_capitals_removes_its_row(cx: &mut TestAppContext) {
    let alert = cx.update(AlertInHand::install);
    let (app, core) = core_app(cx).await;
    is_not_installed(&core);
    core.route_status(Method::Delete, GAME_PATH, NO_CONTENT, None);
    app.update(cx, |model, _| keep(model, &[(GAME, None)]));
    let (_, window) = cx.add_window_view(|_, _| Empty);
    for (kind, method, path) in [
        (Kind::Uninstall, Method::Post, UNINSTALL_GAME),
        (Kind::RemoveFromLibrary, Method::Delete, GAME_PATH),
    ] {
        window.update(|window, cx| {
            let from = AskedFrom::page_of(app.read(cx));
            remove_from(&app, "GitHub.com/Acme/Game", kind, from, window, cx);
        });
        if kind == Kind::RemoveFromLibrary {
            alert.answer(AlertAnswer::Go, window);
        }
        let is_recorded = |model: &AppModel, _: &App| model.services.arrows.is_being_removed(GAME);
        assert!(app.read_with(window, is_recorded), "{kind:?}");
        core.wait_call(method, path).await;
        turns(&app, ArrowState::Uninstalling, window);
        turns(&app, ArrowState::Ready, window);
    }
}

#[gpui::test]
async fn an_arrow_without_a_row_is_asked_about_by_its_name(cx: &mut TestAppContext) {
    let alert = cx.update(AlertInHand::install);
    let (app, core) = core_app(cx).await;
    is_not_installed(&core);
    app.update(cx, |model, _| keep(model, &[]));
    let (_, window) = cx.add_window_view(|_, _| Empty);
    window.update(|window, cx| {
        let from = AskedFrom::page_of(app.read(cx));
        remove_from(&app, GAME, Kind::RemoveFromLibrary, from, window, cx);
    });
    let title = alert.question().map(|asked| asked.title);
    assert_eq!(title, Some("Remove game?".into()));
    alert.answer(AlertAnswer::Go, window);
    core.wait_call(Method::Delete, GAME_PATH).await;
}

#[gpui::test]
async fn no_question_comes_between_the_answer_and_the_new_state_of_the_row(
    cx: &mut TestAppContext
) {
    let alert = cx.update(AlertInHand::install);
    let (app, core) = core_app(cx).await;
    is_not_installed(&core);
    core.route_status(Method::Delete, GAME_PATH, NO_CONTENT, None);
    let (tell, mut answered) = mpsc::unbounded_channel();
    app.update(cx, |model, _| {
        keep(model, &[(GAME, None)]);
        let arrows = &model.services.arrows;
        arrows.set_catalog_refresh(move || tell.send(()).unwrap());
    });
    let (_, window) = cx.add_window_view(|_, _| Empty);
    press(&app, Kind::RemoveFromLibrary, window);
    press(&app, Kind::RemoveFromLibrary, window);
    alert.answer(AlertAnswer::Go, window);
    assert_eq!(alert.question(), None);
    assert_eq!(answered.recv().await, Some(()));
    press(&app, Kind::RemoveFromLibrary, window);
    let detail = ArrowDetail {
        namespace: GAME.into(),
        state: ArrowState::Ready,
        user_installed: true,
        ..ArrowDetail::default()
    };
    window.update(|window, cx| {
        let from = AskedFrom::page_of(app.read(cx));
        let kind = Kind::Uninstall;
        let dropped = RemovalAsked { detail, kind, from };
        ask_and_remove(&app, move |_| Some(dropped), window, cx).detach();
    });
    assert_eq!(alert.question(), None);
    app.read_with(window, |model, _| {
        keep(model, &[]);
        keep(model, &[(GAME, None)]);
    });
    press(&app, Kind::RemoveFromLibrary, window);
    assert!(alert.question().is_some());
}

#[gpui::test]
async fn a_row_at_rest_again_is_asked_about_before_core_has_answered(cx: &mut TestAppContext) {
    let alert = cx.update(AlertInHand::install);
    let (app, core) = core_app(cx).await;
    is_not_installed(&core);
    core.route_fn(Method::Delete, GAME_PATH, |_| std::future::pending());
    let released = Arc::new(Notify::new());
    let held = released.clone();
    core.route_fn(Method::Post, UNINSTALL_GAME, move |_| {
        let held = held.clone();
        async move {
            held.notified().await;
            let (status, data) = (ACCEPTED, None);
            Ok(ApiResult { status, data })
        }
    });
    app.update(cx, |model, _| keep(model, &[(GAME, None)]));
    let (_, window) = cx.add_window_view(|_, _| Empty);
    press(&app, Kind::Uninstall, window);
    core.wait_call(Method::Post, UNINSTALL_GAME).await;
    press(&app, Kind::RemoveFromLibrary, window);
    assert_eq!(alert.question(), None);
    turns(&app, ArrowState::Uninstalling, window);
    turns(&app, ArrowState::Ready, window);
    press(&app, Kind::RemoveFromLibrary, window);
    assert!(alert.question().is_some());
    let (tell, mut answered) = mpsc::unbounded_channel();
    app.read_with(window, |model, _| {
        let arrows = &model.services.arrows;
        arrows.set_catalog_refresh(move || tell.send(()).unwrap());
    });
    alert.answer(AlertAnswer::Go, window);
    released.notify_one();
    assert_eq!(answered.recv().await, Some(()));
    app.read_with(window, |model, _| {
        let is_under_way = model.services.arrows.is_being_removed(GAME);
        assert!(is_under_way, "the late answer ended another removal");
    });
}

#[gpui::test]
async fn a_second_press_without_a_question_sends_nothing(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    app.update(cx, |model, _| {
        keep(model, &[(GAME, None)]);
        let library = &model.services.library;
        library.enter(LOCAL_CONNECTION_ID);
        library.edit(|tree| tree.nodes = vec![TreeNode::arrow("a"), TreeNode::arrow(GAME)]);
    });
    let (tell, mut answered) = mpsc::unbounded_channel();
    app.read_with(cx, |model, _| {
        let arrows = &model.services.arrows;
        arrows.set_catalog_refresh(move || tell.send(()).unwrap());
    });
    let (_, window) = cx.add_window_view(|_, _| Empty);
    press(&app, Kind::Uninstall, window);
    core.wait_call(Method::Post, UNINSTALL_GAME).await;
    assert_eq!(answered.recv().await, Some(()));
    let waits = AwaitedLanding {
        host: LOCAL_CONNECTION_ID.into(),
        arrow: GAME.into(),
        landing: Landing::Before("a".into()),
        asked_after_read: 0,
    };
    app.update(window, |model, _| model.landings.expect(waits));
    press(&app, Kind::Uninstall, window);
    let landed = [TreeNode::arrow(GAME), TreeNode::arrow("a")];
    let rows = app.update(window, |model, _| rows_after_landing(model));
    assert_eq!(rows, landed, "it stopped before it touched anything");
}
