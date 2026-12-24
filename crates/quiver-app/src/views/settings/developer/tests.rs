use gpui::TestAppContext;
use quiver_state::domain::ConnectionStatus;
use quiver_state::settings::SettingsTab;
use serde_json::{json, Value};

use crate::demo::{settings as demo, Scenario};
use crate::model::build_indicator;
use crate::views::settings::testing::OpenSettings;

const SWITCHES: [(&str, &[&str]); 4] = [
    (
        "settings.autoregister",
        &["manifold", "fletcher", "enabled"],
    ),
    (
        "settings.config.auto-retry",
        &["arrows", "auto_retry", "enabled"],
    ),
    (
        "settings.config.recommendations",
        &["recommendation", "enabled"],
    ),
    ("settings.config.port-forwarding", &["netbridge", "enabled"]),
];

fn patch(
    path: &[&str],
    value: Value,
) -> Value {
    path.iter()
        .rev()
        .fold(value, |inside, key| json!({ *key: inside }))
}

fn is_on(
    config: &Value,
    path: &[&str],
) -> bool {
    let value = path.iter().fold(config, |inside, key| &inside[*key]);
    value.as_bool().unwrap_or_default()
}

#[gpui::test]
async fn every_switch_sends_the_other_value(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Developer, cx)
        .await
        .with_config()
        .await;
    let config = demo::config().configured;
    for (switch, path) in SWITCHES {
        open.press(switch);
        let wanted = patch(path, json!(!is_on(&config, path)));
        assert_eq!(open.sent().await, wanted, "{switch}");
    }
}

#[gpui::test]
async fn every_number_and_time_sends_what_was_typed(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Developer, cx)
        .await
        .with_config()
        .await;
    for (id, typed, wanted) in [
        (
            "version-check-interval",
            "12h",
            json!({"arrows": {"version_check_interval": "12h"}}),
        ),
        (
            "fetch-timeout",
            "45s",
            json!({"manifold": {"fetch_timeout": "45s"}}),
        ),
        (
            "retries",
            "5",
            json!({"arrows": {"auto_retry": {"retries": 5}}}),
        ),
        (
            "per-provider-limit",
            "30",
            json!({"search": {"per_provider_limit": 30}}),
        ),
        (
            "provider-timeout",
            "20s",
            json!({"search": {"provider_timeout": "20s"}}),
        ),
        (
            "unmarked-min-stars",
            "80",
            json!({"search": {"unmarked": {"min_stars": 80}}}),
        ),
        (
            "recommendations-refresh",
            "9h",
            json!({"recommendation": {"refresh_interval": "9h"}}),
        ),
    ] {
        open.type_into(&format!("settings.config.{id}"), typed);
        assert_eq!(open.sent().await, wanted, "{id}");
    }
}

#[gpui::test]
async fn a_changed_option_is_reset_with_a_press(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Developer, cx).await;
    for (reset, wanted) in [
        (
            "settings.config.retries.reset",
            json!({"arrows": {"auto_retry": {"retries": null}}}),
        ),
        (
            "settings.autoregister.reset",
            json!({"manifold": {"fletcher": {"enabled": null}}}),
        ),
    ] {
        open.show_config(|config| {
            config.configured["arrows"]["auto_retry"]["retries"] = json!(9);
            config.configured["manifold"]["fletcher"]["enabled"] = json!(false);
        });
        open.press(reset);
        assert_eq!(open.sent().await, wanted);
    }
}

#[gpui::test]
async fn the_builds_and_the_own_arrows_are_switched_and_reset(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Developer, cx).await;
    let shown = |open: &OpenSettings| {
        open.app(|app| [build_indicator(app).shown(), app.show_self_components])
    };
    let before = shown(&open);
    open.press("settings.indicator");
    open.press("settings.own-components");
    assert_eq!(shown(&open), before.map(|is_shown| !is_shown));
    open.press("settings.indicator.reset");
    open.press("settings.own-components.reset");
    assert_eq!(shown(&open), before);
}

#[gpui::test]
async fn the_console_opens_from_its_row(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Developer, cx).await;
    open.press("settings.console.open");
    assert!(open.app(|app| app.console_open));
}

#[gpui::test]
async fn the_examples_change_with_the_scenario(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Developer, cx).await;
    open.pick("settings.mock.scenario", "Empty");
    let scenario = open.window.update(|_, cx| *cx.global::<Scenario>());
    assert_eq!(scenario, Scenario::Empty);
    assert!(open.app(|app| app.services.arrows.entries().is_empty()));
}

#[gpui::test]
async fn the_examples_can_lose_their_core_and_get_it_back(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Developer, cx).await;
    let status = |open: &OpenSettings| open.app(|app| app.services.status.status());
    open.press("settings.mock.unreachable");
    assert_eq!(status(&open), ConnectionStatus::Disconnected);
    open.press("settings.mock.unreachable");
    assert_eq!(status(&open), ConnectionStatus::Ready);
}
