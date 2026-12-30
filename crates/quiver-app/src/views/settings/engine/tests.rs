use std::future::pending;

use gpui::TestAppContext;
use quiver_state::core_api::Method;
use quiver_state::domain::ConnectionStatus;
use quiver_state::settings::{EngineState, PatchResult, QuiverPart, SettingsTab};
use serde_json::json;

use crate::demo::settings as demo;
use crate::views::refused::testing::Refusals;
use crate::views::settings::core::testing::{
    check_of, failure, stable, update_of, with_two_versions,
};
use crate::views::settings::core::CoreSettings;
use crate::views::settings::testing::{change_all, OpenSettings, CONFIG};
use crate::views::starting::testing::wait_for;

const PATH: &str = "/v0/system/path";
const CHANNELS: &str = "/v0/arrow/github.com%2Frabbytesoftware%2Fquiver.core/channels";

#[gpui::test]
async fn every_control_sends_what_it_was_set_to(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Engine, cx)
        .await
        .with_config()
        .await;
    open.type_into("settings.engine.port-start", "7100");
    let start = json!({"netbridge": {"ephemeral_port_start": 7100}});
    assert_eq!(open.sent().await, start);
    open.type_into("settings.engine.port-end", "7200");
    let end = json!({"netbridge": {"ephemeral_port_end": 7200}});
    assert_eq!(open.sent().await, end);
    open.press("settings.engine.logs-disk");
    assert_eq!(open.sent().await, json!({"logger": {"enabled": false}}));
    open.pick("settings.engine.logs-level", "Debug");
    assert_eq!(open.sent().await, json!({"logger": {"level": "debug"}}));
    open.pick("settings.engine.channel-select", "stable");
    let channel = json!({"arrows": {"self_update_channel": "stable"}});
    assert_eq!(open.sent().await, channel);
}

#[gpui::test]
async fn every_changed_setting_can_be_reset(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Engine, cx).await;
    for (reset, wanted) in [
        (
            "settings.engine.port-start.reset",
            json!({"netbridge": {"ephemeral_port_start": null}}),
        ),
        (
            "settings.engine.port-end.reset",
            json!({"netbridge": {"ephemeral_port_end": null}}),
        ),
        (
            "settings.engine.logs-disk.reset",
            json!({"logger": {"enabled": null}}),
        ),
        (
            "settings.engine.logs-level.reset",
            json!({"logger": {"level": null}}),
        ),
        (
            "settings.engine.channel.reset",
            json!({"arrows": {"self_update_channel": null}}),
        ),
    ] {
        open.show_config(|config| change_all(&mut config.configured));
        open.press(reset);
        assert_eq!(open.sent().await, wanted);
    }
}

#[gpui::test]
async fn a_port_that_is_no_number_is_not_sent_and_the_field_shows_the_real_one(
    cx: &mut TestAppContext
) {
    let mut open = OpenSettings::on(SettingsTab::Engine, cx)
        .await
        .with_config()
        .await;
    open.type_into("settings.engine.port-start", "many");
    assert_eq!(open.typed("ephemeral_port_start"), "7000");
    open.type_into("settings.engine.port-end", "7200");
    let end = json!({"netbridge": {"ephemeral_port_end": 7200}});
    assert_eq!(open.sent().await, end);
    assert_eq!(open.typed("ephemeral_port_end"), "7999");
}

#[gpui::test]
async fn a_second_field_keeps_its_text_until_it_is_answered(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Engine, cx)
        .await
        .with_config()
        .await;
    open.api.route_fn(Method::Patch, CONFIG, |_| pending());
    open.type_into("settings.engine.port-start", "7100");
    open.type_into("settings.engine.port-end", "7200");
    open.core.update(open.window, |core, cx| {
        let mut config = demo::config();
        config.configured["netbridge"]["ephemeral_port_start"] = json!(7100);
        let result = PatchResult {
            applied: vec!["netbridge.ephemeral_port_start".into()],
            rejected: Vec::new(),
        };
        core.engine.patched(Ok((result, config)));
        core.engine_changed(cx);
    });
    open.window.run_until_parked();
    let typed = ["ephemeral_port_start", "ephemeral_port_end"].map(|port| open.typed(port));
    assert_eq!(typed, ["7100", "7200"]);
}

#[gpui::test]
async fn a_config_that_could_not_be_read_is_read_again(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Engine, cx).await;
    open.core.update(open.window, |core, cx| {
        core.engine = EngineState::default();
        core.engine.loaded(Err("no answer".into()));
        core.engine_changed(cx);
    });
    open.window.run_until_parked();
    open.press("settings.engine.retry");
    wait_for(&open.core, open.window, |core| core.model.is_some()).await;
}

#[gpui::test]
async fn the_channels_that_could_not_be_read_are_read_again(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Engine, cx).await;
    open.core.update(open.window, |core, cx| {
        core.channels = Some(Err(failure("no answer")));
        cx.notify();
    });
    open.window.run_until_parked();
    open.press("settings.engine.channel.retry");
    let is_read = |core: &CoreSettings| matches!(core.channels, Some(Ok(_)));
    wait_for(&open.core, open.window, is_read).await;
}

fn is_read(core: &CoreSettings) -> [bool; 3] {
    let has_channels = matches!(core.channels, Some(Ok(_)));
    [core.engine.is_read(), has_channels, core.path.is_read()]
}

fn core_restarts(open: &mut OpenSettings) {
    open.app(|app| {
        let status = &app.services.status;
        status.set_status(ConnectionStatus::Disconnected);
        status.set_status(ConnectionStatus::Ready);
    });
    open.window.run_until_parked();
}

#[gpui::test]
async fn only_what_could_not_be_read_is_read_once_core_is_back(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Engine, cx).await;
    wait_for(&open.core, open.window, |core| is_read(core) == [true; 3]).await;
    core_restarts(&mut open);
    let after_a_restart = open.core.read_with(open.window, |core, _| is_read(core));
    assert_eq!(after_a_restart, [true; 3]);
    open.core.update(open.window, |core, _| {
        core.engine.loaded(Err("Core is starting".into()));
        core.channels = Some(Err(failure("Core is starting")));
        core.path.loaded(Err(failure("Core is starting")));
        assert_eq!(is_read(core), [false; 3]);
    });
    core_restarts(&mut open);
    wait_for(&open.core, open.window, |core| is_read(core) == [true; 3]).await;
    for asked in [CONFIG, CHANNELS, PATH] {
        assert_eq!(open.api.calls_to(Method::Get, asked), 1, "{asked}");
    }
}

#[gpui::test]
async fn the_path_is_set_up_with_a_press(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Engine, cx).await;
    let ready = json!({"bin_dir": "/bin", "on_path": true, "configured": true, "files": []});
    open.api.route(Method::Post, PATH, ready);
    open.press("settings.engine.path.setup");
    let is_ready = |core: &CoreSettings| core.path.status.as_ref().is_some_and(|path| path.on_path);
    wait_for(&open.core, open.window, is_ready).await;
}

#[gpui::test]
async fn a_path_that_could_not_be_set_up_is_told_and_can_be_pressed_again(cx: &mut TestAppContext) {
    let (app, api) = with_two_versions(cx).await;
    let mut refusals = Refusals::of(&app, cx);
    let mut open = OpenSettings::of(app, api, SettingsTab::Engine, cx);
    open.api
        .route_error(Method::Post, PATH, 500, "the profile is read-only");
    open.press("settings.engine.path.setup");
    refusals
        .is_told_alone("Couldn't set up PATH", "The profile is read-only.")
        .await;
    let is_setting_up = open
        .core
        .read_with(open.window, |core, _| core.path.setting_up);
    assert!(!is_setting_up);
}

#[gpui::test]
async fn core_is_checked_and_updated_from_its_rows(cx: &mut TestAppContext) {
    let (app, api) = with_two_versions(cx).await;
    let mut open = OpenSettings::of(app, api, SettingsTab::Engine, cx);
    open.press("settings.core.check");
    let check = check_of(QuiverPart::Core);
    open.api.wait_call(Method::Patch, &check).await;
    open.find_a_release(QuiverPart::Core);
    open.press("settings.core.update");
    let update = update_of(&stable());
    open.api.wait_call(Method::Post, &update).await;
}

#[gpui::test]
async fn check_stays_where_it_is_when_an_update_is_found(cx: &mut TestAppContext) {
    const CHECK: &str = "settings.core.check";
    let (app, api) = with_two_versions(cx).await;
    let mut open = OpenSettings::of(app, api, SettingsTab::Engine, cx)
        .with_config()
        .await;
    let offered = |core: &CoreSettings| core.updates.card(QuiverPart::Core).available.is_some();
    wait_for(&open.core, open.window, offered).await;
    open.find_nothing(QuiverPart::Core);
    assert!(!open.core.read_with(open.window, |core, _| offered(core)));
    let before = open.window.debug_bounds(CHECK).unwrap();
    open.find_a_release(QuiverPart::Core);
    assert!(open.core.read_with(open.window, |core, _| offered(core)));
    assert_eq!(open.window.debug_bounds(CHECK), Some(before));
}
