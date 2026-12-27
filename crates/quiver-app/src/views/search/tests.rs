use gpui::{size, Entity, TestAppContext, VisualTestContext};
use gpui_component::Root;
use quiver_state::core_api::{ApiResult, FakeCoreApi, Method};
use quiver_state::search::AppInField;
use serde_json::json;
use tokio::sync::Notify;

use super::*;
use crate::views::showing::{app_of_the_boards, click};
use crate::views::starting::testing::{core_app, wait_for};

pub(super) fn show<'a>(
    app: &Entity<AppModel>,
    path: SearchPath,
    cx: &'a mut TestAppContext,
) -> (Entity<SearchView>, &'a mut VisualTestContext) {
    let app = app.clone();
    let (root, window) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|cx| SearchView::new(app, path, window, cx));
        Root::new(view, window, cx)
    });
    let view = root.read_with(window, |root, _| root.view().clone());
    let view = view.downcast().expect("the search page");
    window.simulate_resize(size(px(1440.0), px(1400.0)));
    window.run_until_parked();
    (view, window)
}

#[gpui::test]
async fn an_answer_is_told_apart_by_what_is_in_the_library(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
    let (view, window) = show(&app, SearchPath::everything("rust"), cx);
    let model = view.read_with(window, |view, _| view.results.clone());
    assert_eq!((model.vault.len(), model.network.len()), (1, 1));
    let line = model.source_line.as_ref().expect("the pass has ended");
    assert_eq!((line.sources, line.unavailable), (2, 1));
}

#[gpui::test]
async fn the_page_of_an_app_goes_back_to_the_app(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
    let parent = AppInField {
        namespace: "github.com/rabbyte/minecraft".into(),
        name: "Minecraft Server".into(),
        icon: None,
        accepts: Vec::new(),
    };
    let path = SearchPath::in_app(parent.clone(), "");
    app.update(cx, |app, cx| {
        app.replace(Route::results(path.clone()), cx);
    });
    let (_, window) = show(&app, path, cx);
    click(window, "search.back");
    let route = app.read_with(window, |app, _| app.route().clone());
    assert_eq!(route, Route::arrow(parent.namespace));
}

#[gpui::test]
async fn the_types_of_an_app_that_is_not_in_the_library_are_read(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    app.update(cx, |app, _| app.demo = false);
    let parent = "github.com%2Facme%2Fbuilder";
    core.route(
        Method::Get,
        &format!("/v0/arrow/{parent}"),
        json!({
            "namespace": "github.com/acme/builder", "name": "Builder", "description": "",
            "state": "absent", "user_installed": false,
            "accepts": [{"key": "mod", "label": "Mod", "plural": "Mods"}]
        }),
    );
    core.route(
        Method::Get,
        &format!("/v0/arrow/{parent}/manifest"),
        json!({
            "namespace": "github.com/acme/builder", "name": "Builder", "tags": null,
            "variables": [], "targets": {}, "manifest": {}
        }),
    );
    let path = SearchPath {
        app: Some(AppInField {
            namespace: "github.com/acme/builder".into(),
            name: "Builder".into(),
            icon: None,
            accepts: Vec::new(),
        }),
        words: String::new(),
    };
    let (view, window) = show(&app, path, cx);
    let types = |view: &SearchView| view.path.app.as_ref().map_or(0, |app| app.accepts.len());
    wait_for(&view, window, |view| types(view) == 1).await;
}

const LAB: &str = "lab";
const PLATFORM: &str = "/v0/system/platform";
const HERE: &str = "/v0/search?q=rust&limit=100&os=linux%2Famd64";
const THERE: &str = "/v0/search?q=rust&limit=100&os=darwin%2Farm64";

fn finds(
    core: &FakeCoreApi,
    path: &str,
    namespace: &str,
) {
    let found = json!([{"namespace": namespace, "name": "Rust", "known": true}]);
    core.route(Method::Get, path, found);
}

fn go_to_the_lab(
    app: &Entity<AppModel>,
    core: &FakeCoreApi,
    window: &VisualTestContext,
) {
    core.set_active_host(LAB);
    core.route(Method::Get, PLATFORM, json!({"platform": "darwin/arm64"}));
    app.read_with(window, |app, _| app.services.host.enter(LAB));
}

fn shown(view: &SearchView) -> Vec<String> {
    let results = &view.results;
    let shown = results.vault.iter().chain(&results.network);
    shown.map(|found| found.found.namespace.clone()).collect()
}

#[gpui::test]
async fn an_open_search_searches_again_on_the_host_that_is_gone_to(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    app.update(cx, |app, _| app.demo = false);
    core.route(Method::Get, PLATFORM, json!({"platform": "linux/amd64"}));
    finds(&core, HERE, "github.com/a/here");
    let (view, window) = show(&app, SearchPath::everything("rust"), cx);
    wait_for(&view, window, |view| shown(view) == ["github.com/a/here"]).await;
    let answer = Arc::new(Notify::new());
    let held = answer.clone();
    core.route_fn(Method::Get, THERE, move |_| {
        let held = held.clone();
        async move {
            held.notified().await;
            let data =
                Some(json!([{"namespace": "github.com/a/there", "name": "Rust", "known": true}]));
            Ok(ApiResult { status: 200, data })
        }
    });
    go_to_the_lab(&app, &core, window);
    core.wait_call(Method::Get, THERE).await;
    window.run_until_parked();
    view.read_with(window, |view, _| {
        assert_eq!(
            shown(view),
            Vec::<String>::new(),
            "the old results go at once"
        );
        assert_eq!(view.path.words, "rust");
        let state = view.session.store.snapshot();
        assert_eq!((state.query.as_str(), state.local_error), ("rust", false));
    });
    answer.notify_one();
    wait_for(&view, window, |view| shown(view) == ["github.com/a/there"]).await;
}

#[gpui::test]
async fn a_search_opened_again_on_another_host_does_not_show_what_was_found_before(
    cx: &mut TestAppContext
) {
    let (app, core) = core_app(cx).await;
    app.update(cx, |app, _| app.demo = false);
    core.route(Method::Get, PLATFORM, json!({"platform": "linux/amd64"}));
    finds(&core, HERE, "github.com/a/here");
    finds(&core, THERE, "github.com/a/there");
    let (view, window) = show(&app, SearchPath::everything("rust"), cx);
    wait_for(&view, window, |view| shown(view) == ["github.com/a/here"]).await;
    window.update(|window, _| window.remove_window());
    drop(view);
    window.run_until_parked();
    go_to_the_lab(&app, &core, window);
    let (view, window) = show(&app, SearchPath::everything("rust"), window);
    wait_for(&view, window, |view| shown(view) == ["github.com/a/there"]).await;
}

#[gpui::test]
async fn without_words_another_host_is_asked_nothing(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    app.update(cx, |app, _| app.demo = false);
    let (view, window) = show(&app, SearchPath::everything(" "), cx);
    go_to_the_lab(&app, &core, window);
    wait_for(&view, window, |view| view.host == LAB).await;
    view.update(window, |view, cx| {
        view.path = SearchPath::everything("rust");
        view.ask(cx);
    });
    core.wait_call(Method::Get, THERE).await;
    let asked = core.calls().into_iter().map(|call| call.path);
    assert_eq!(asked.take(2).collect::<Vec<_>>(), [PLATFORM, THERE]);
}

fn comes_back(
    app: &Entity<AppModel>,
    window: &VisualTestContext,
) {
    app.read_with(window, |app, _| {
        app.services.host.connect(&app.services.host.id());
    });
    window.run_until_parked();
}

#[gpui::test]
async fn the_same_host_that_comes_back_is_asked_nothing(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    app.update(cx, |app, _| app.demo = false);
    core.route(Method::Get, PLATFORM, json!({"platform": "linux/amd64"}));
    finds(&core, HERE, "github.com/a/here");
    let (view, window) = show(&app, SearchPath::everything("rust"), cx);
    wait_for(&view, window, |view| shown(view) == ["github.com/a/here"]).await;
    comes_back(&app, window);
    view.read_with(window, |view, _| {
        let kept = view.session.store.snapshot().local.into_iter();
        let kept: Vec<_> = kept.map(|entry| entry.namespace).collect();
        assert_eq!(kept, ["github.com/a/here"]);
    });
}

#[gpui::test]
async fn a_search_that_failed_is_repeated_once_its_host_is_there(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    app.update(cx, |app, _| app.demo = false);
    core.route(Method::Get, PLATFORM, json!({"platform": "linux/amd64"}));
    core.route_error(Method::Get, HERE, 502, "no answer");
    let (view, window) = show(&app, SearchPath::everything("rust"), cx);
    wait_for(&view, window, |view| view.session.has_failed()).await;
    finds(&core, HERE, "github.com/a/here");
    comes_back(&app, window);
    wait_for(&view, window, |view| shown(view) == ["github.com/a/here"]).await;
}

#[gpui::test]
async fn enter_pressed_for_a_search_on_another_host_is_kept(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    let window = cx.add_empty_window();
    go_to_the_lab(&app, &core, window);
    let session = app.read_with(window, |app, _| {
        let session = SearchSession::new(&app.services, app.handle().clone());
        app.services.host.enter("another");
        session
    });
    session.request_submit("rust");
    session.show(SearchPath::everything("rust").ask());
    let state = session.store.snapshot();
    assert_eq!(
        (state.query.as_str(), state.submit_query.as_deref()),
        ("rust", Some("rust"))
    );
}
