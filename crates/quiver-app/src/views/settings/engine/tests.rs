use std::sync::Arc;

use gpui::TestAppContext;
use quiver_state::core_api::Method;
use quiver_state::settings::{EngineState, PatchResult, QuiverPart, SettingsTab};
use serde_json::{json, Value};

use crate::demo::settings as demo;
use crate::views::settings::core::testing::{
    check_of, failure, stable, update_of, with_two_versions, NeverAnswers,
};
use crate::views::settings::core::CoreSettings;
use crate::views::settings::testing::OpenSettings;
use crate::views::starting::testing::wait_for;

const PATH: &str = "/v0/system/path";

fn change_all(config: &mut Value) {
    config["netbridge"]["ephemeral_port_start"] = json!(8000);
    config["netbridge"]["ephemeral_port_end"] = json!(9000);
    config["logger"] = json!({"enabled": false, "level": "debug"});
    config["arrows"]["self_update_channel"] = json!("stable");
}

#[gpui::test]
async fn every_control_sends_what_it_was_set_to(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Engine, cx)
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
    let mut open = OpenSettings::on(SettingsTab::Engine, cx);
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
async fn what_was_typed_is_sent_when_the_page_is_left(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Engine, cx)
        .with_config()
        .await;
    open.type_without_enter("settings.engine.port-end", "7200");
    let end = json!({"netbridge": {"ephemeral_port_end": 7200}});
    assert_eq!(open.leave().all().await, [end]);
}

#[gpui::test]
async fn what_is_no_value_is_dropped_when_the_page_is_left(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Engine, cx)
        .with_config()
        .await;
    open.type_without_enter("settings.engine.port-end", "many");
    assert_eq!(open.leave().all().await, Vec::<Value>::new());
}

#[gpui::test]
async fn a_second_field_keeps_its_text_until_it_is_answered(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Engine, cx)
        .with_config()
        .await;
    open.core.update(open.window, |core, cx| {
        core.send_through(Arc::new(NeverAnswers), cx);
    });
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
    let mut open = OpenSettings::on(SettingsTab::Engine, cx);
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
    let mut open = OpenSettings::on(SettingsTab::Engine, cx);
    open.core.update(open.window, |core, cx| {
        core.channels = Some(Err(failure("no answer")));
        cx.notify();
    });
    open.window.run_until_parked();
    open.press("settings.engine.channel.retry");
    let is_read = |core: &CoreSettings| matches!(core.channels, Some(Ok(_)));
    wait_for(&open.core, open.window, is_read).await;
}

#[gpui::test]
async fn the_path_is_set_up_with_a_press(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Engine, cx);
    let ready = json!({"bin_dir": "/bin", "on_path": true, "configured": true, "files": []});
    open.api.route(Method::Post, PATH, ready);
    open.press("settings.engine.path.setup");
    let is_ready = |core: &CoreSettings| core.path.status.as_ref().is_some_and(|path| path.on_path);
    wait_for(&open.core, open.window, is_ready).await;
}

#[gpui::test]
async fn core_is_checked_and_updated_from_its_rows(cx: &mut TestAppContext) {
    let (app, api) = with_two_versions(cx);
    let mut open = OpenSettings::of(app, api, SettingsTab::Engine, cx);
    open.press("settings.core.check");
    let check = check_of(QuiverPart::Core);
    open.api.wait_call(Method::Patch, &check).await;
    open.find_a_release(QuiverPart::Core);
    open.press("settings.core.update");
    let update = update_of(&stable());
    open.api.wait_call(Method::Post, &update).await;
}
