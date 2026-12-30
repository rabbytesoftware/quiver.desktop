use gpui::TestAppContext;
use quiver_state::console::{NewEntry, Note, StreamState, Tone, CONSOLE_FEATURE};
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_state::domain::ConnectionStatus;
use serde_json::{json, Value};

use super::rig::Rig;
use crate::shell::testing::tap;
use crate::views::starting::testing::core_app;

const LOGS: &str = "/v0/console/logs?level=debug";
const LOGS_AFTER_THE_SECOND: &str = "/v0/console/logs?level=debug&since=2";
const FIRST_WAIT_MS: u64 = 1000;

fn with_a_console(core: &FakeCoreApi) {
    let versions = json!({"version": "1", "features": [CONSOLE_FEATURE]});
    core.route(Method::Get, "/versions", versions);
    core.route(Method::Get, "/v0/console/commands", json!({"commands": []}));
}

async fn connected(cx: &mut TestAppContext) -> (Rig<'_>, FakeCoreApi) {
    let (app, core) = core_app(cx).await;
    with_a_console(&core);
    app.read_with(cx, |model, _| {
        model.services.status.set_status(ConnectionStatus::Ready);
    });
    let mut rig = Rig::of(app, cx);
    rig.dock
        .update(rig.cx, |dock, _| dock.controller.state.clear());
    rig.open();
    (rig, core)
}

fn log(seq: u64) -> Value {
    json!({"type": "log", "seq": seq, "level": "info", "msg": "line"})
}

fn ready(seq: u64) -> Value {
    json!({"type": "ready", "seq": seq})
}

#[gpui::test]
async fn a_connection_that_comes_back_shows_every_line_once(cx: &mut TestAppContext) {
    let (mut rig, core) = connected(cx).await;
    let stream = core.wait_stream(LOGS, 0).await;
    for frame in [log(1), log(2), ready(2)] {
        stream.send_json(frame);
    }
    rig.take_in().await;
    assert_eq!(rig.sequence(), [1, 2]);

    stream.close(None);
    rig.wait_for(|dock| dock.controller.state.stream == StreamState::Reconnecting)
        .await;
    assert!(rig
        .dock
        .read_with(rig.cx, |dock, _| dock.streams.is_empty()));
    rig.let_pass(FIRST_WAIT_MS);
    let stream = core.wait_stream(LOGS_AFTER_THE_SECOND, 0).await;
    let seen = |rig: &Rig| {
        rig.dock
            .read_with(rig.cx, |dock, _| dock.controller.state.stream)
    };
    assert_eq!(seen(&rig), StreamState::Reconnecting);
    for frame in [log(2), log(3), log(4), ready(4)] {
        stream.send_json(frame);
    }
    rig.take_in().await;
    assert_eq!(rig.sequence(), [1, 2, 3, 4]);
    assert_eq!(seen(&rig), StreamState::Live);
}

#[gpui::test]
async fn a_stream_that_ends_at_once_is_followed_by_one_that_gives_lines(cx: &mut TestAppContext) {
    let (mut rig, core) = connected(cx).await;
    core.wait_stream(LOGS, 0).await.close(None);
    rig.wait_for(|dock| dock.controller.state.stream == StreamState::Reconnecting)
        .await;
    let opened_so_far = core.open_count(LOGS);
    rig.let_pass(FIRST_WAIT_MS);
    let stream = core.wait_stream(LOGS, opened_so_far).await;
    for frame in [log(1), log(2), ready(2)] {
        stream.send_json(frame);
    }
    rig.take_in().await;
    assert_eq!(rig.sequence(), [1, 2]);
}

#[gpui::test]
async fn lines_that_come_after_the_log_was_read_are_added_to_it(cx: &mut TestAppContext) {
    let (mut rig, core) = connected(cx).await;
    let stream = core.wait_stream(LOGS, 0).await;
    stream.send_json(log(1));
    stream.send_json(ready(1));
    rig.take_in().await;
    stream.send_json(log(2));
    rig.take_in().await;
    assert_eq!(rig.sequence(), [1, 2]);
}

#[gpui::test]
async fn a_command_says_that_the_core_is_away(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    let mut rig = Rig::of(app, cx);
    rig.open();
    rig.write("list");
    tap("enter", rig.cx);
    rig.wait_for(|dock| dock.commands.is_empty()).await;
    let said = rig.newest();
    let is_told = matches!(
        &said,
        NewEntry::Note { tone: Tone::Error, note: Note::Text(text) } if !text.is_empty()
    );
    assert!(is_told, "{said:?}");
    assert_eq!(rig.written(), "");
    assert!(rig.has_keyboard());
}
