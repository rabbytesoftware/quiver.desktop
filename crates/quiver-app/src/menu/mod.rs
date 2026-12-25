mod actions;
mod bar;
mod bindings;

use gpui::{App, Window};
use quiver_state::settings::SettingsTab;
use quiver_ui::has_open_modal;

pub use actions::*;
pub use bindings::{ARROW_WINDOW, CONSOLE};

use crate::model::{app_model, navigate, AppModel, Route};
use crate::window::{bring_main_forward, close_window, quit_soon, ClosedBy};

pub fn install(cx: &mut App) {
    cx.bind_keys(bindings::bindings());
    handle_app(cx);
    handle_window(cx);
    handle_shell(cx);
    if cfg!(target_os = "macos") {
        cx.set_menus(bar::menus());
    }
}

fn handle_app(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| quit_soon(cx));
    cx.on_action(|_: &ShowAbout, _| show_about());
    cx.on_action(|_: &HideApp, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
}

fn handle_window(cx: &mut App) {
    cx.on_action(|_: &Minimize, cx| in_active_window(cx, |window, _| window.minimize_window()));
    cx.on_action(|_: &CloseWindow, cx| {
        in_active_window(cx, |window, cx| close_window(window, ClosedBy::Person, cx));
    });
    cx.on_action(|_: &FocusNext, cx| in_active_window(cx, |window, _| window.focus_next()));
    cx.on_action(|_: &FocusPrevious, cx| in_active_window(cx, |window, _| window.focus_prev()));
}

fn handle_shell(cx: &mut App) {
    cx.on_action(|_: &GoBack, cx| in_front(cx, |cx| app_model(cx).update(cx, AppModel::back)));
    cx.on_action(|_: &GoForward, cx| {
        in_front(cx, |cx| app_model(cx).update(cx, AppModel::forward));
    });
    cx.on_action(|_: &OpenSettings, cx| in_front(cx, open_settings));
    cx.on_action(|_: &ToggleConsole, cx| {
        in_front(cx, |cx| app_model(cx).update(cx, AppModel::toggle_console));
    });
}

fn open_settings(cx: &mut App) {
    bring_main_forward(cx);
    let tab = SettingsTab::General;
    navigate(cx, Route::Settings { tab });
}

fn in_front(
    cx: &mut App,
    act: fn(&mut App),
) {
    cx.defer(move |cx| {
        if !is_behind_a_dialog(cx) {
            act(cx);
        }
    });
}

fn is_behind_a_dialog(cx: &mut App) -> bool {
    let Some(window) = cx.active_window() else {
        return false;
    };
    window
        .update(cx, |_, window, cx| has_open_modal(window, cx))
        .is_ok_and(|has_one| has_one)
}

#[cfg(target_os = "macos")]
fn show_about() {
    quiver_platform::macos::show_about_panel();
}

#[cfg(not(target_os = "macos"))]
fn show_about() {}

fn in_active_window(
    cx: &mut App,
    act: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    let Some(window) = cx.active_window() else {
        return;
    };
    cx.defer(move |cx| {
        if window.update(cx, |_, window, cx| act(window, cx)).is_err() {
            log::debug!("the window of a command closed before it ran");
        }
    });
}

#[cfg(test)]
mod tests {
    use gpui::prelude::*;
    use gpui::{div, KeyBinding, TestAppContext, VisualTestContext};
    use quiver_theme::Mode;
    use quiver_ui::Dialog;

    use super::*;
    use crate::demo::testing::demo_app;
    use crate::shell::AppShell;
    use crate::window::testing::{rooted, wear};

    const ASKING: &str = "asking";

    type Close = fn(&mut VisualTestContext);

    struct Asking;

    impl Render for Asking {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            Dialog::new(ASKING).open(true).child("Really?")
        }
    }

    struct TwoStops;

    impl Render for TwoStops {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            div()
                .child(div().id("first").tab_index(0))
                .child(div().id("last").tab_index(0))
        }
    }

    #[gpui::test]
    fn tab_reaches_a_window_in_which_nothing_has_the_focus(cx: &mut TestAppContext) {
        cx.update(|cx| {
            wear(cx, Mode::Light);
            install(cx);
        });
        let (_, cx) = rooted(cx, |_, _| TwoStops);
        cx.update(|window, _| window.activate_window());
        let mut after = |key: &str| {
            cx.update(|window, _| window.blur());
            cx.run_until_parked();
            cx.simulate_keystrokes(key);
            cx.run_until_parked();
            cx.update(|window, cx| window.focused(cx))
        };
        let (first, last) = (after("tab"), after("shift-tab"));
        assert!(first.is_some() && last.is_some());
        assert_ne!(first, last);
    }

    #[gpui::test]
    fn close_works_from_the_keyboard_and_from_the_menu(cx: &mut TestAppContext) {
        cx.update(|cx| {
            wear(cx, Mode::Light);
            install(cx);
        });
        let by_key = |cx: &mut VisualTestContext| cx.simulate_keystrokes("secondary-w");
        let by_menu = |cx: &mut VisualTestContext| {
            TestAppContext::update(cx, |cx| cx.dispatch_action(&CloseWindow));
        };
        let ways: [(&str, Close); 2] = [("key", by_key), ("menu", by_menu)];
        for (way, close) in ways {
            let (_, cx) = rooted(&mut *cx, |_, _| TwoStops);
            cx.update(|window, _| window.activate_window());
            close(cx);
            cx.run_until_parked();
            assert!(cx.windows().is_empty(), "{way}");
        }
    }

    #[gpui::test]
    async fn no_key_acts_on_the_page_behind_a_dialog(cx: &mut TestAppContext) {
        let app = demo_app(cx).await;
        let library = Route::Library;
        app.update(cx, |app, cx| {
            app.navigate(library.clone(), cx);
            app.navigate(Route::Downloads, cx);
            app.back(cx);
        });
        cx.update(|cx| {
            wear(cx, Mode::Light);
            install(cx);
        });
        let model = app.clone();
        let (_, cx) = rooted(cx, |window, cx| AppShell::new(model, window, cx));
        cx.update(|window, _| window.activate_window());
        let mut after = |keys: &str| {
            cx.simulate_keystrokes(keys);
            cx.run_until_parked();
            app.read_with(cx, |app, _| (app.route().clone(), app.console_open))
        };
        let asking = [
            "secondary-[",
            "alt-left",
            "secondary-]",
            "alt-right",
            "secondary-,",
            "secondary-`",
        ];
        let settings = Route::Settings {
            tab: SettingsTab::General,
        };
        assert_eq!(after("secondary-]"), (Route::Downloads, false));
        assert_eq!(after("secondary-["), (library.clone(), false));

        cx.update(|_, cx| {
            let dialog = cx.new(|_| Asking);
            app.update(cx, |app, cx| app.open_modal(ASKING, dialog.into(), cx));
        });
        cx.run_until_parked();
        for keys in asking {
            cx.simulate_keystrokes(keys);
            cx.run_until_parked();
            let shown = app.read_with(cx, |app, _| (app.route().clone(), app.console_open));
            assert_eq!(shown, (library.clone(), false), "{keys}");
        }

        app.update(cx, |app, cx| app.close_modal(ASKING, cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("secondary-, secondary-`");
        cx.run_until_parked();
        let shown = app.read_with(cx, |app, _| (app.route().clone(), app.console_open));
        assert_eq!(shown, (settings, true));
    }

    #[gpui::test]
    #[should_panic(expected = "not implemented")]
    fn a_key_for_minimise_gets_as_far_as_the_window_that_a_test_cannot_minimise(
        cx: &mut TestAppContext
    ) {
        cx.update(|cx| {
            wear(cx, Mode::Light);
            install(cx);
            cx.bind_keys([KeyBinding::new("f5", Minimize, None)]);
        });
        let (_, cx) = rooted(cx, |_, _| TwoStops);
        cx.update(|window, _| window.activate_window());
        cx.simulate_keystrokes("f5");
    }
}
