use std::future::pending;

use gpui::TestAppContext;
use quiver_state::core_api::Method;
use quiver_state::settings::{QuiverPart, SettingsTab, UpdateRows};

use super::walk::Walk;
use crate::views::settings::core::testing::{check_of, failure, with_two_versions};
use crate::views::settings::core::CoreSettings;
use crate::views::settings::testing::CONFIG;

const CORE: QuiverPart = QuiverPart::Core;

fn know_a_release_and_fail_to_check(walk: &mut Walk<'_>) {
    for found in [Ok(Some("v99".to_owned())), Err(failure("no answer"))] {
        walk.with_core(|core, cx| core.checked(CORE, found, cx));
    }
}

fn rows_of(core: &CoreSettings) -> UpdateRows {
    core.updates.card(CORE).rows().unwrap()
}

#[gpui::test]
async fn retry_pressed_twice_starts_no_update(cx: &mut TestAppContext) {
    for (tab, retry, presses) in [
        (SettingsTab::Engine, "settings.core.retry", 11),
        (SettingsTab::General, "settings.about.core.retry", 7),
    ] {
        for key in ["enter", "space"] {
            let (app, api) = with_two_versions(cx);
            let check = check_of(CORE);
            api.route_fn(Method::Patch, &check, |_| pending());
            let mut walk = Walk::of(app, tab, cx);
            know_a_release_and_fail_to_check(&mut walk);
            walk.walk_to(retry, presses);
            walk.tap(key);
            api.wait_call(Method::Patch, &check).await;
            let checking = walk.read_core(rows_of);
            assert_eq!(checking.retry, None, "{retry}");
            assert!(checking.can_update, "{retry}");
            walk.tap(key);
            assert_eq!(walk.read_core(rows_of), checking, "{retry} {key}");
        }
    }
}

#[gpui::test]
fn a_reset_pressed_twice_leaves_the_switch_beside_it_alone(cx: &mut TestAppContext) {
    for key in ["enter", "space"] {
        let (app, api) = with_two_versions(cx);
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

#[gpui::test]
fn a_row_keeps_the_keyboard_while_its_only_control_left_is_disabled(cx: &mut TestAppContext) {
    let mut walk = Walk::on(SettingsTab::Engine, cx);
    walk.with_core(|core, cx| core.checked(CORE, Err(failure("no answer")), cx));
    walk.walk_to("settings.core.retry", 11);
    walk.with_core(|core, cx| {
        core.updates.begin_check(CORE);
        cx.notify();
    });
    walk.standing_on("settings.core.check");
    walk.tap("tab");
    walk.standing_on("settings.engine.path.setup");
}
