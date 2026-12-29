use super::*;

const SHORTER: &str = "/v0/search?q=serve&limit=100";

fn paths(api: &FakeCoreApi) -> Vec<String> {
    let calls = api.calls().into_iter();
    calls.map(|call| call.path).collect()
}

#[tokio::test(start_paused = true)]
async fn words_that_were_typed_on_before_their_turn_are_never_asked() {
    let rig = rig();
    for words in ["s", "se", "serve", "server"] {
        rig.controller.set_query(words, false);
    }
    rig.wait_phase(SearchPhase::Local).await;
    tokio::task::yield_now().await;
    assert_eq!(paths(&rig.api), [LANE_A]);
}

#[tokio::test(start_paused = true)]
async fn words_whose_turn_came_ask_for_themselves() {
    let rig = rig();
    rig.controller.set_query("serve", false);
    rig.api.wait_call(Method::Get, SHORTER).await;
    rig.controller.set_query("server", false);
    rig.wait_phase(SearchPhase::Local).await;
    assert_eq!(paths(&rig.api), [SHORTER, LANE_A]);
}

#[tokio::test(start_paused = true)]
async fn enter_before_the_last_words_does_not_take_them_to_the_network() {
    let rig = rig();
    rig.controller.set_query("serve", false);
    rig.controller.submit();
    rig.controller.set_query("server", false);
    rig.wait_phase(SearchPhase::Local).await;
    tokio::task::yield_now().await;
    assert_eq!(paths(&rig.api), [LANE_A]);
}

#[tokio::test(start_paused = true)]
async fn a_search_that_was_left_before_its_turn_asks_nothing() {
    let rig = rig();
    rig.controller.set_query("server", false);
    rig.controller.submit();
    rig.controller.dispose();
    let next = SearchController::new(Arc::new(rig.api.clone()), rig.store.clone());
    next.set_query("server", false);
    rig.wait_phase(SearchPhase::Local).await;
    tokio::task::yield_now().await;
    assert_eq!(paths(&rig.api), [LANE_A]);
}
