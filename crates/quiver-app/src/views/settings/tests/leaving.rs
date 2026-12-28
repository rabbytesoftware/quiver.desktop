use gpui::TestAppContext;
use quiver_state::core_api::Method;
use serde_json::{json, Value};

use super::settings_in_the_shell::SettingsInTheShell;
use crate::model::Route;
use crate::views::settings::testing::CONFIG;

const START: &str = "settings.engine.port-start";
const END: &str = "settings.engine.port-end";
const REFUSED: u16 = 422;

fn end(port: u16) -> Value {
    json!({"netbridge": {"ephemeral_port_end": port}})
}

#[gpui::test]
async fn what_was_typed_is_sent_when_the_page_is_left(cx: &mut TestAppContext) {
    let mut open = SettingsInTheShell::open(cx).await;
    open.type_into(END, "7200");
    open.go_to(Route::Library);
    open.core.wait_call(Method::Patch, CONFIG).await;
    assert_eq!(open.changes(), [end(7200)]);
}

#[gpui::test]
async fn what_is_no_value_is_dropped_when_the_page_is_left(cx: &mut TestAppContext) {
    let mut open = SettingsInTheShell::open(cx).await;
    open.type_into(END, "many");
    open.go_to(Route::Library);
    open.show_engine().await;
    assert_eq!(open.changes(), Vec::<Value>::new());
}

#[gpui::test]
async fn a_page_opened_again_waits_for_the_change_the_last_one_sent(cx: &mut TestAppContext) {
    let mut open = SettingsInTheShell::open(cx).await;
    open.type_into(END, "7200");
    open.go_to(Route::Library);
    open.core.wait_call(Method::Patch, CONFIG).await;
    let answers = open.answers.clone();
    tokio::join!(open.show_engine(), async { answers.add_permits(1) });
    assert_eq!(open.typed("ephemeral_port_end"), "7200");

    open.type_into(START, "7100");
    open.press("enter");
    open.answers.add_permits(1);
    open.core.wait_calls(Method::Patch, CONFIG, 2).await;
    open.is_answered().await;
    let start = json!({"netbridge": {"ephemeral_port_start": 7100}});
    assert_eq!(open.changes(), [end(7200), start]);
    let typed = ["ephemeral_port_start", "ephemeral_port_end"].map(|port| open.typed(port));
    assert_eq!(typed, ["7100", "7200"]);
}

#[gpui::test]
async fn a_change_that_is_refused_after_the_page_was_left_is_told(cx: &mut TestAppContext) {
    let mut open = SettingsInTheShell::open(cx).await;
    open.type_into(END, "1");
    let taken = "the port is taken";
    open.core.route_error(Method::Patch, CONFIG, REFUSED, taken);
    open.go_to(Route::Library);
    open.is_told("Couldn't save the settings", "The port is taken.")
        .await;
}

#[gpui::test]
async fn a_value_core_rejects_after_the_page_was_left_is_told(cx: &mut TestAppContext) {
    let mut open = SettingsInTheShell::open(cx).await;
    open.type_into(END, "1");
    let rejected = json!({"key": "netbridge.ephemeral_port_end", "message": "out of range"});
    let answer = json!({"applied": [], "rejected": [rejected]});
    open.core.route(Method::Patch, CONFIG, answer);
    open.go_to(Route::Library);
    open.is_told("Couldn't save the settings", "Out of range.")
        .await;
}

#[gpui::test]
async fn a_change_that_is_refused_on_the_page_is_told_and_leaves_no_note(cx: &mut TestAppContext) {
    let mut open = SettingsInTheShell::open(cx).await;
    let taken = "the port is taken";
    open.core.route_error(Method::Patch, CONFIG, REFUSED, taken);
    open.type_into(END, "7200");
    open.press("enter");
    open.is_told("Couldn't save the settings", "The port is taken.")
        .await;
}

#[gpui::test]
async fn a_value_core_rejects_on_the_page_is_said_beside_its_field_alone(cx: &mut TestAppContext) {
    let mut open = SettingsInTheShell::open(cx).await;
    let rejected = json!({"key": "netbridge.ephemeral_port_end", "message": "out of range"});
    let answer = json!({"applied": [], "rejected": [rejected]});
    open.core.route(Method::Patch, CONFIG, answer);
    open.type_into(END, "1");
    open.press("enter");
    open.is_answered().await;
    open.is_told_nothing();
}
