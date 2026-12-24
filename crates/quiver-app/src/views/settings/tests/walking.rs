use gpui::TestAppContext;
use quiver_state::settings::SettingsTab;

use super::walk::Walk;
use crate::model::Route;

#[gpui::test]
async fn tab_walks_through_general_and_back(cx: &mut TestAppContext) {
    let mut walk = Walk::on(SettingsTab::General, cx).await;
    walk.there_and_back(&["settings.language", "settings.about.check"]);
}

#[gpui::test]
async fn tab_walks_through_appearance_and_back(cx: &mut TestAppContext) {
    let mut walk = Walk::on(SettingsTab::Appearance, cx).await;
    walk.press("settings.theme.manual");
    walk.there_and_back(&[
        "settings.theme.auto",
        "settings.theme.manual",
        "theme-scheme-auto",
        "theme-scheme-light",
        "theme-scheme-dark",
        "theme-swatch-0-0",
        "theme-swatch-0-1",
        "theme-swatch-0-2",
        "theme-swatch-0-3",
        "theme-swatch-0-4",
        "theme-swatch-0-5",
        "theme-swatch-0-6",
        "theme-swatch-0-7",
        "theme-swatch-0-8",
        "theme-page-right",
        "theme-knob",
        "settings.side.left",
        "settings.side.right",
    ]);
}

#[gpui::test]
async fn tab_walks_through_remote_control_and_back(cx: &mut TestAppContext) {
    let mut walk = Walk::on(SettingsTab::Remote, cx).await;
    walk.there_and_back(&[
        "remote.control",
        "remote.row.lab.switch",
        "remote.row.lab.remove",
        "remote.row.nas.switch",
        "remote.row.nas.remove",
        "remote.add",
    ]);
}

#[gpui::test]
async fn tab_walks_through_engine_and_back(cx: &mut TestAppContext) {
    let mut walk = Walk::on(SettingsTab::Engine, cx).await;
    walk.change_the_config();
    walk.there_and_back(&[
        "settings.engine.port-start.reset",
        "settings.engine.port-start",
        "settings.engine.port-end.reset",
        "settings.engine.port-end",
        "settings.engine.logs-disk.reset",
        "settings.engine.logs-disk",
        "settings.engine.logs-level.reset",
        "settings.engine.logs-level",
        "settings.engine.channel.reset",
        "settings.engine.channel-select",
        "settings.core.check",
        "settings.engine.path.setup",
    ]);
}

#[gpui::test]
async fn tab_walks_through_developer_and_back(cx: &mut TestAppContext) {
    let mut walk = Walk::on(SettingsTab::Developer, cx).await;
    walk.there_and_back(&[
        "settings.mock.scenario",
        "settings.mock.unreachable",
        "settings.indicator",
        "settings.console.open",
        "settings.own-components",
        "settings.autoregister",
        "settings.config.version-check-interval",
        "settings.config.fetch-timeout",
        "settings.config.auto-retry",
        "settings.config.retries",
        "settings.config.per-provider-limit",
        "settings.config.provider-timeout",
        "settings.config.unmarked-min-stars",
        "settings.config.recommendations",
        "settings.config.recommendations-refresh",
        "settings.config.port-forwarding",
    ]);
}

#[gpui::test]
async fn escape_leaves_every_page_where_it_is(cx: &mut TestAppContext) {
    let mut walk = Walk::on(SettingsTab::General, cx).await;
    for tab in SettingsTab::ALL {
        walk.go_to(tab);
        walk.press("settings.search");
        walk.tap("tab");
        let before = walk.focused();
        walk.tap("escape");
        assert_eq!(
            (walk.route(), walk.focused()),
            (Route::Settings { tab }, before)
        );
    }
}
