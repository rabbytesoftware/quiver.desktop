use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    px, size, Bounds, Context, Entity, Pixels, SharedString, TestAppContext, VisualTestContext,
    Window,
};
use quiver_state::settings::SettingsTab;
use quiver_ui::{tell_in_alert, AlertNotice, AlertSight, Dialog, ToastKind};

use super::testing::{open, place_around_the_window, press, tap};
use crate::model::{AppModel, ArrowDialog, Route};
use crate::views::alert_in_hand::AlertInHand;
use crate::views::arrow_page::SETTINGS;
use crate::views::refused::testing::{notice, press as press_of};

#[gpui::test]
async fn each_button_of_the_header_and_the_footer_does_its_work(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    let settings = Route::Settings {
        tab: SettingsTab::General,
    };
    press("sidebar.settings", cx);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &settings));
    press("sidebar.back", cx);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &Route::Home));
    press("sidebar.forward", cx);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &settings));
    press("sidebar.build", cx);
    app.read_with(cx, |app, _| assert!(app.console_open));
}

#[gpui::test]
async fn the_page_of_settings_follows_the_route_and_keeps_the_focus(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    cx.update(|window, _| window.activate_window());
    let shown = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        app.read_with(cx, |app, _| app.route().clone())
    };
    let of = |tab| Route::Settings { tab };
    app.update(cx, |app, cx| app.navigate(of(SettingsTab::Remote), cx));
    assert_eq!(shown(cx), of(SettingsTab::Remote));
    press("settings.tab.general", cx);
    assert_eq!(shown(cx), of(SettingsTab::General));
    app.update(cx, |app, cx| app.navigate(of(SettingsTab::Remote), cx));
    assert_eq!(shown(cx), of(SettingsTab::Remote));
    app.update(cx, |app, cx| app.navigate(of(SettingsTab::General), cx));
    cx.run_until_parked();
    press("sidebar.search", cx);
    let before = cx.update(|window, cx| window.focused(cx));
    app.update(cx, |app, cx| app.navigate(of(SettingsTab::Engine), cx));
    cx.run_until_parked();
    assert!(before.is_some());
    assert_eq!(cx.update(|window, cx| window.focused(cx)), before);
    tap("escape", cx);
    assert_eq!(shown(cx), of(SettingsTab::Engine));
}

fn place(
    selector: String,
    cx: &mut VisualTestContext,
) -> Bounds<Pixels> {
    cx.debug_bounds(Box::leak(selector.into_boxed_str()))
        .unwrap()
}

#[gpui::test]
async fn a_toast_waits_until_the_window_is_the_active_one(cx: &mut TestAppContext) {
    const A_TOAST: Duration = Duration::from_millis(2600);
    let (app, cx) = open(cx).await;
    app.update(cx, |app, cx| app.show_toast(ToastKind::Error, "unseen", cx));
    let after_its_time = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        cx.executor().advance_clock(A_TOAST);
        cx.run_until_parked();
        app.read_with(cx, |app, _| app.toast())
    };
    let unseen = Some((ToastKind::Error, "unseen".into()));
    assert_eq!(after_its_time(cx), unseen);
    cx.update(|window, _| window.activate_window());
    cx.deactivate_window();
    assert_eq!(after_its_time(cx), unseen);
    cx.update(|window, _| window.activate_window());
    assert_eq!(after_its_time(cx), None);
}

#[gpui::test]
async fn the_words_of_a_large_card_follow_each_other_at_every_size(cx: &mut TestAppContext) {
    const GAP: Pixels = px(30.0);
    let arrow = |name: &str| Route::arrow(format!("github.com/rabbyte/{name}"));
    let cards = [
        ("home.featured", Route::Home),
        ("downloads.current", Route::Downloads),
        ("arrow.hero", arrow("grafana")),
        ("arrow.hero", arrow("minecraft")),
    ];
    for (width, height) in [(1440.0, 900.0), (800.0, 600.0)] {
        for (card, route) in cards.clone() {
            let (app, cx) = open(cx).await;
            cx.simulate_resize(size(px(width), px(height)));
            app.update(cx, |model, cx| model.navigate(route, cx));
            cx.run_until_parked();
            let source = place(format!("{card}.source"), cx);
            let name = place(format!("{card}.name"), cx);
            let description = place(format!("{card}.description"), cx);
            let at = format!("{card} at {width}");
            assert!(source.bottom() <= name.top(), "{at}");
            assert!(name.bottom() <= description.top(), "{at}");
            assert!(description.top() - name.bottom() <= GAP, "{at}");
            if width < 1440.0 {
                assert!(name.top() - source.bottom() <= GAP, "{at}");
            }
        }
    }
}

#[gpui::test]
async fn the_x_of_a_pinned_toast_closes_it_under_the_pointer_and_by_keyboard(
    cx: &mut TestAppContext
) {
    let (app, cx) = open(cx).await;
    let closes: [fn(&mut VisualTestContext); 2] = [
        |cx| press("remote.toast.close", cx),
        |cx| {
            cx.update(|window, _| window.focus_prev());
            tap("enter", cx);
        },
    ];
    for close in closes {
        app.update(cx, |app, cx| app.pin_toast(ToastKind::Error, "stays", cx));
        cx.run_until_parked();
        close(cx);
        assert_eq!(app.read_with(cx, |app, _| app.toast()), None);
    }
}

#[gpui::test]
async fn the_keyboard_goes_back_to_where_it_was_once_no_toast_is_left_to_close(
    cx: &mut TestAppContext
) {
    let (app, cx) = open(cx).await;
    cx.update(|window, _| window.activate_window());
    press("sidebar.search", cx);
    let before = cx.update(|window, cx| window.focused(cx));
    assert!(before.is_some());
    let leaves: [fn(&mut AppModel, &mut Context<AppModel>); 2] =
        [AppModel::close_pinned_toast, |app, cx| {
            app.show_toast(ToastKind::Success, "over it", cx);
        }];
    for leave in leaves {
        app.update(cx, |app, cx| {
            app.pin_toast(ToastKind::Error, "first", cx);
            app.pin_toast(ToastKind::Error, "second", cx);
        });
        cx.run_until_parked();
        reach_the_x(cx);
        tap("enter", cx);
        assert_eq!(told_in_a_toast(&app, cx), Some("second".into()));
        let still = cx.update(|window, cx| window.focused(cx));
        assert_ne!(still, before, "there is another one to close");
        app.update(cx, leave);
        cx.run_until_parked();
        assert_eq!(cx.update(|window, cx| window.focused(cx)), before);
    }
}

struct Asking {
    is_drawn: bool,
}

impl Render for Asking {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        Dialog::new("asking").open(self.is_drawn)
    }
}

#[gpui::test]
async fn a_dialog_in_between_does_not_change_where_the_keyboard_goes_back_to(
    cx: &mut TestAppContext
) {
    let (app, cx) = open(cx).await;
    cx.update(|window, _| window.activate_window());
    press("sidebar.search", cx);
    let before = cx.update(|window, cx| window.focused(cx));
    app.update(cx, |app, cx| {
        app.pin_toast(ToastKind::Error, "stays", cx);
    });
    cx.run_until_parked();
    reach_the_x(cx);
    app.update(cx, |app, cx| {
        let asking = cx.new(|_| Asking { is_drawn: true }).into();
        app.open_modal("asking", asking, cx);
    });
    cx.run_until_parked();
    let in_dialog = cx.update(|window, cx| window.focused(cx));
    assert!(in_dialog.is_some() && in_dialog != before);
    app.update(cx, |app, cx| app.close_modal("asking", cx));
    cx.run_until_parked();
    reach_the_x(cx);
    tap("enter", cx);
    assert_eq!(told_in_a_toast(&app, cx), None);
    assert_eq!(cx.update(|window, cx| window.focused(cx)), before);
}

#[gpui::test]
async fn a_dialog_that_is_not_drawn_yet_does_not_keep_the_keyboard_from_going_back(
    cx: &mut TestAppContext
) {
    let (app, cx) = open(cx).await;
    cx.update(|window, _| window.activate_window());
    app.update(cx, |app, cx| {
        app.pin_toast(ToastKind::Error, "stays", cx);
        let asking = cx.new(|_| Asking { is_drawn: false }).into();
        app.open_modal("asking", asking, cx);
    });
    cx.run_until_parked();
    press("sidebar.search", cx);
    let before = cx.update(|window, cx| window.focused(cx));
    assert!(before.is_some());
    reach_the_x(cx);
    tap("enter", cx);
    assert_eq!(told_in_a_toast(&app, cx), None);
    assert_eq!(cx.update(|window, cx| window.focused(cx)), before);
}

#[gpui::test]
async fn tab_from_the_place_around_the_window_begins_at_its_first_control(cx: &mut TestAppContext) {
    cx.update(crate::menu::install);
    let (app, cx) = open(cx).await;
    cx.update(|window, _| window.activate_window());
    let around_the_window = place_around_the_window(&app, cx);
    app.update(cx, |app, cx| app.pin_toast(ToastKind::Error, "stays", cx));
    cx.run_until_parked();
    for (key, ends_at) in [("tab", "first"), ("shift-tab", "last")] {
        cx.update(|window, _| {
            window.blur();
            match ends_at {
                "first" => window.focus_next(),
                _ => window.focus_prev(),
            }
        });
        cx.run_until_parked();
        let end = cx.update(|window, cx| window.focused(cx));
        cx.update(|window, _| window.focus(&around_the_window));
        cx.run_until_parked();
        tap("enter", cx);
        assert!(cx.update(|window, _| around_the_window.is_focused(window)));
        tap(key, cx);
        assert_eq!(cx.update(|window, cx| window.focused(cx)), end, "{key}");
    }
}

fn told_in_a_toast(
    app: &Entity<AppModel>,
    cx: &VisualTestContext,
) -> Option<SharedString> {
    app.read_with(cx, |app, _| app.toast().map(|(_, message)| message))
}

#[gpui::test]
async fn a_refusal_lies_over_an_open_dialog_which_stays_and_gets_the_focus_back(
    cx: &mut TestAppContext
) {
    let (app, cx) = open(cx).await;
    let alert = cx.update(|window, cx| {
        window.activate_window();
        AlertInHand::install(cx)
    });
    let dialog = ArrowDialog::Settings;
    app.update(cx, |model, cx| {
        model.open_arrow("github.com/rabbyte/grafana", Some(dialog), cx);
    });
    cx.run_until_parked();
    let focused = |cx: &mut VisualTestContext| cx.update(|window, cx| window.focused(cx));
    let before = focused(cx);
    assert!(before.is_some());
    let refused = press_of("Couldn't stop Grafana");
    app.update(cx, |model, cx| model.refuse(refused, cx));
    cx.run_until_parked();
    let told = notice("Couldn't stop Grafana", "No room left.");
    assert_eq!((alert.notice(), focused(cx)), (Some(told), None));
    let is_open = |app: &AppModel, _: &gpui::App| app.modals.is_open(SETTINGS);
    assert!(app.read_with(cx, is_open));
    alert.sight(AlertSight::Seen, cx);
    assert!(app.read_with(cx, is_open));
    assert_eq!((focused(cx), told_in_a_toast(&app, cx)), (before, None));
}

fn reach_the_x(cx: &mut VisualTestContext) {
    cx.update(|window, _| {
        window.blur();
        window.focus_prev();
    });
    cx.run_until_parked();
}

fn tell(cx: &mut VisualTestContext) {
    let notice = AlertNotice {
        title: "not saved a.txt".into(),
        message: None,
        agree: "OK".into(),
    };
    cx.update(|window, cx| tell_in_alert(notice, |_, _, _| {}, window, cx));
    cx.run_until_parked();
}

#[gpui::test]
async fn the_x_of_a_toast_that_had_the_keyboard_gives_it_back_after_an_alert_too(
    cx: &mut TestAppContext
) {
    for goes_during_the_alert in [false, true] {
        let (app, cx) = open(cx).await;
        let alert = cx.update(|window, cx| {
            window.activate_window();
            AlertInHand::install(cx)
        });
        press("sidebar.search", cx);
        let focused = |cx: &mut VisualTestContext| cx.update(|window, cx| window.focused(cx));
        let before = focused(cx);
        app.update(cx, |app, cx| app.pin_toast(ToastKind::Error, "stays", cx));
        cx.run_until_parked();
        reach_the_x(cx);
        let the_x = focused(cx);
        tell(cx);
        assert_eq!(focused(cx), None);
        if goes_during_the_alert {
            app.update(cx, AppModel::close_pinned_toast);
            cx.run_until_parked();
        }
        alert.sight(AlertSight::Seen, cx);
        if !goes_during_the_alert {
            assert_eq!(focused(cx), the_x);
            tap("enter", cx);
        }
        assert_eq!(told_in_a_toast(&app, cx), None);
        assert!(before.is_some());
        assert_eq!(focused(cx), before, "{goes_during_the_alert}");
    }
}
