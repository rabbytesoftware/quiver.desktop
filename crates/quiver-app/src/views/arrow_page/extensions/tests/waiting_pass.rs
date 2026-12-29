use std::sync::Arc;

use quiver_state::store::search_pass::SearchController;
use quiver_state::store::SearchStore;
use tokio::runtime::{Builder, Runtime};
use tokio::task::yield_now;

use super::*;

const DISCOVER: &str = "/v0/search/discover";
const LATER: &str = "later";

fn searches_on_a_paused_clock(rig: &mut PageRig<'_>) -> Runtime {
    let mut builder = Builder::new_current_thread();
    let clock = builder.enable_all().start_paused(true).build().unwrap();
    let services = rig.app.read_with(rig.window, |app, _| app.services.clone());
    section(rig).update(rig.window, |section, _| {
        section.session = SearchSession::new(&services, clock.handle().clone());
    });
    clock
}

fn asked_of_the_network_once_a_later_search_asks(
    core: &FakeCoreApi,
    clock: &Runtime,
) -> Vec<serde_json::Value> {
    let later = SearchController::new(Arc::new(core.clone()), SearchStore::default());
    clock.block_on(async {
        yield_now().await;
        later.set_query(LATER, true);
        core.wait_call(Method::Post, DISCOVER).await;
        yield_now().await;
    });
    core.bodies(Method::Post, DISCOVER)
}

#[gpui::test]
async fn a_cleared_field_asks_the_network_nothing(cx: &mut TestAppContext) {
    let mut rig = page_with_extensions(cx).await;
    let clock = searches_on_a_paused_clock(&mut rig);
    type_words(&mut rig, WORDS);
    rig.window.simulate_keystrokes("escape");
    let asked = asked_of_the_network_once_a_later_search_asks(&rig.core, &clock);
    assert_eq!(asked, [json!({"q": LATER})]);
}

#[gpui::test]
async fn going_on_to_the_search_page_leaves_the_network_to_that_page(cx: &mut TestAppContext) {
    let mut rig = page_with_extensions(cx).await;
    let clock = searches_on_a_paused_clock(&mut rig);
    type_words(&mut rig, WORDS);
    rig.window.simulate_keystrokes("enter");
    let is_there = rig
        .app
        .read_with(rig.window, |app, _| app.route().is_results());
    let asked = asked_of_the_network_once_a_later_search_asks(&rig.core, &clock);
    assert_eq!((is_there, asked), (true, vec![json!({"q": LATER})]));
}
