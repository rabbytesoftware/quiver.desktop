use gpui::TestAppContext;
use quiver_state::settings::SettingsTab;

use super::testing::{open, press};
use crate::model::Route;

#[gpui::test]
fn each_button_of_the_header_and_the_footer_does_its_work(cx: &mut TestAppContext) {
    let (app, cx) = open(cx);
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
