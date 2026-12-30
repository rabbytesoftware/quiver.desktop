use std::future::pending;

use gpui::TestAppContext;
use quiver_state::core_api::Method;
use quiver_state::settings::SettingsTab;

use super::walk::Walk;
use crate::views::settings::core::testing::with_two_versions;
use crate::views::settings::testing::CONFIG;

#[gpui::test]
async fn a_reset_pressed_twice_leaves_the_switch_beside_it_alone(cx: &mut TestAppContext) {
    for key in ["enter", "space"] {
        let (app, api) = with_two_versions(cx).await;
        api.route_fn(Method::Patch, CONFIG, |_| pending());
        let mut walk = Walk::of(app, SettingsTab::Engine, cx);
        walk.change_the_config();
        walk.walk_to("settings.engine.logs-disk.reset", 10);
        walk.tap(key);
        assert!(walk.read_core(|core| core.engine.loading), "{key}");
        walk.reset_the_config();
        walk.tap(key);
        assert!(!walk.read_core(|core| core.engine.loading), "{key}");
        walk.tap("tab");
        walk.standing_on("settings.engine.logs-disk");
    }
}
