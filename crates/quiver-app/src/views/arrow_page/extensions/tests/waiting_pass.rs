use serde_json::Value;
use tokio::runtime::Runtime;

use super::*;
use crate::views::search::session::testing::{
    asked_of_the_network_once_a_later_search_asks, paused_clock, session_on, LATER,
};

const LAB: &str = "lab";

fn searches_on_a_paused_clock(rig: &mut PageRig<'_>) -> Runtime {
    let clock = paused_clock();
    let session = session_on(&clock, &rig.app, rig.window);
    section(rig).update(rig.window, |section, _| section.session = session);
    clock
}

fn biomes() -> Value {
    json!({"q": WORDS, "extends": "github.com/acme/game"})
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

#[gpui::test]
async fn a_page_that_is_left_asks_nothing(cx: &mut TestAppContext) {
    let mut rig = page_with_extensions(cx).await;
    let clock = searches_on_a_paused_clock(&mut rig);
    type_words(&mut rig, WORDS);
    let left = section(&rig).downgrade();
    let PageRig {
        core, page, window, ..
    } = rig;
    drop(page);
    window.update(|window, _| window.remove_window());
    assert!(left.upgrade().is_none(), "the section is still held");
    let asked = asked_of_the_network_once_a_later_search_asks(&core, &clock);
    let among_what_is_known = core.calls_to(Method::Get, BIOMES);
    assert_eq!((asked, among_what_is_known), (vec![json!({"q": LATER})], 0));
}

#[gpui::test]
async fn a_page_that_stays_on_another_host_asks_that_host_once(cx: &mut TestAppContext) {
    let mut rig = page_with_extensions(cx).await;
    let clock = searches_on_a_paused_clock(&mut rig);
    type_words(&mut rig, WORDS);
    rig.core.set_active_host(LAB);
    rig.app
        .read_with(rig.window, |app, _| app.services.host.enter(LAB));
    wait_for(&section(&rig), rig.window, |section| section.host == LAB).await;
    let asked = asked_of_the_network_once_a_later_search_asks(&rig.core, &clock);
    let among_what_is_known = rig.core.calls_to(Method::Get, BIOMES);
    let expected = vec![biomes(), json!({"q": LATER})];
    assert_eq!((asked, among_what_is_known), (expected, 1));
}
