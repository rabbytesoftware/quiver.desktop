use gpui::TestAppContext;

use crate::model::ArrowDialog;
use crate::views::open_app::{OpenApp, Place, DESIGNED};
use crate::views::showing::click;

const ARROW: &str = "github.com/rabbyte/minecraft";
const STOPPED: &str = "github.com/rabbyte/valheim";
const LONG: &str = "github.com/rabbyte/a-very-long-repository-name-for-one-arrow";

#[gpui::test]
async fn the_header_and_the_first_section_stand_where_they_are_designed(cx: &mut TestAppContext) {
    let places: [Place; 8] = [
        ("arrow.settings", [282.0, 84.0, 820.0, 540.0]),
        ("art-header.source", [308.0, 98.0, 528.0, 15.4]),
        ("art-header.name", [308.0, 133.7, 528.0, 36.0]),
        ("arrow.settings.close", [1060.0, 96.0, 30.0, 30.0]),
        ("arrow.settings.general", [290.0, 214.0, 184.0, 36.0]),
        ("arrow.settings.variables", [290.0, 252.0, 184.0, 36.0]),
        ("Details.heading", [510.0, 222.0, 564.0, 22.0]),
        ("Installed.row", [510.0, 250.0, 564.0, 48.0]),
    ];
    let mut open = OpenApp::on_a_dialog(ARROW, ArrowDialog::Settings, cx).await;
    assert_eq!(open.places(&places), places);
}

#[gpui::test]
async fn the_first_variable_stands_where_it_is_designed(cx: &mut TestAppContext) {
    let places: [Place; 1] = [(
        "arrow.settings.value.world_name",
        [854.0, 261.4, 220.0, 32.0],
    )];
    let mut open = OpenApp::on_a_dialog(STOPPED, ArrowDialog::Settings, cx).await;
    click(open.window, "arrow.settings.variables");
    assert_eq!(open.places(&places), places);
}

#[gpui::test]
async fn a_long_name_leaves_the_button_beside_it_in_the_dialog(cx: &mut TestAppContext) {
    let places: [Place; 1] = [("arrow.settings.uninstall", [962.0, 356.0, 112.0, 32.0])];
    let mut open = OpenApp::on_a_dialog(LONG, ArrowDialog::Settings, cx).await;
    assert_eq!(open.places(&places), places);
}

#[gpui::test]
async fn a_long_value_or_description_never_widens_the_dialog(cx: &mut TestAppContext) {
    let mut open = OpenApp::on_a_dialog(LONG, ArrowDialog::Settings, cx).await;
    click(open.window, "arrow.settings.variables");
    for (window, right) in [(DESIGNED, 1074.0), ((800.0, 600.0), 756.0)] {
        open.is_as_large_as(window);
        let ends = [
            "arrow.settings.value.folder_for_everything_that_is_downloaded",
            "arrow.settings.value.release_channel",
            "arrow.settings.value.seconds_before_a_request_is_given_up",
            "ACCESS_TOKEN.row",
        ]
        .map(|name| f32::from(open.window.debug_bounds(name).expect(name).right()));
        assert_eq!(ends, [right; 4], "{window:?}");
    }
}
