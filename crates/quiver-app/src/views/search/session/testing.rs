use std::sync::Arc;

use gpui::{Entity, TestAppContext};
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_state::store::search_pass::SearchController;
use quiver_state::store::SearchStore;
use serde_json::Value;
use tokio::runtime::{Builder, Runtime};
use tokio::task::yield_now;

use super::{GlobalSearch, SearchSession};
use crate::model::AppModel;

const DISCOVER: &str = "/v0/search/discover";
pub const LATER: &str = "later";

pub fn paused_clock() -> Runtime {
    let mut builder = Builder::new_current_thread();
    builder.enable_all().start_paused(true).build().unwrap()
}

pub fn session_on(
    clock: &Runtime,
    app: &Entity<AppModel>,
    cx: &TestAppContext,
) -> SearchSession {
    app.read_with(cx, |app, _| {
        SearchSession::new(&app.services, clock.handle().clone())
    })
}

pub fn share_a_session_on(
    clock: &Runtime,
    app: &Entity<AppModel>,
    cx: &mut TestAppContext,
) {
    let session = session_on(clock, app, cx);
    cx.update(|cx| cx.set_global(GlobalSearch(Arc::new(session))));
}

pub fn asked_of_the_network_once_a_later_search_asks(
    core: &FakeCoreApi,
    clock: &Runtime,
) -> Vec<Value> {
    let later = SearchController::new(Arc::new(core.clone()), SearchStore::default());
    clock.block_on(async {
        yield_now().await;
        later.set_query(LATER, true);
        core.wait_call(Method::Post, DISCOVER).await;
        yield_now().await;
    });
    core.bodies(Method::Post, DISCOVER)
}
