mod actions;
mod bar;
mod bindings;

use gpui::{App, Window};
use quiver_state::settings::SettingsTab;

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
    cx.on_action(|_: &GoBack, cx| app_model(cx).update(cx, |model, cx| model.back(cx)));
    cx.on_action(|_: &GoForward, cx| app_model(cx).update(cx, |model, cx| model.forward(cx)));
    cx.on_action(|_: &OpenSettings, cx| {
        bring_main_forward(cx);
        navigate(
            cx,
            Route::Settings {
                tab: SettingsTab::General,
            },
        );
    });
    cx.on_action(|_: &ToggleConsole, cx| app_model(cx).update(cx, AppModel::toggle_console));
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

    use super::*;
    use crate::window::testing::{rooted, wear};

    type Close = fn(&mut VisualTestContext);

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
