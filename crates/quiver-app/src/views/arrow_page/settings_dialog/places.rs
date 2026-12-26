use gpui::{px, size, TestAppContext, VisualTestContext};
use quiver_ui::install_menu;
use serde_json::json;

use super::testing::turn_to;
use super::SettingsSection;
use crate::model::ArrowDialog;
use crate::views::arrow_page::testing::shown;
use crate::views::open_app::{OpenApp, Place, DESIGNED};
use crate::views::showing::{click, is_shown, PicksFromTheMenu};
use crate::views::starting::testing::GAME;

const ARROW: &str = "github.com/rabbyte/minecraft";
const STOPPED: &str = "github.com/rabbyte/valheim";
const LONG: &str = "github.com/rabbyte/a-very-long-repository-name-for-one-arrow";
const ANOTHER_VERSION: &str =
    "last_version_before_the_ashlands_with_crossplay_and_every_mod (rolling)";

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

const WIDTHS: [((f32, f32), f32, f32); 2] =
    [(DESIGNED, 510.0, 1074.0), ((800.0, 600.0), 244.0, 756.0)];

fn keep_their_place(
    controls: &[&'static str],
    window: &mut VisualTestContext,
) {
    for ((width, height), left, right) in WIDTHS {
        window.simulate_resize(size(px(width), px(height)));
        window.run_until_parked();
        for name in controls {
            let bounds = window.debug_bounds(name).expect(name);
            assert_eq!(bounds.right(), px(right), "{name} at {width}");
            let texts = bounds.left() - px(left);
            assert!(
                texts >= px((right - left) / 3.0),
                "{name} at {width}: {texts}"
            );
        }
    }
}

#[gpui::test]
async fn long_texts_never_move_a_control_out_of_its_place(cx: &mut TestAppContext) {
    let open = OpenApp::on_a_dialog(LONG, ArrowDialog::Settings, cx).await;
    for (section, controls) in [
        (
            "arrow.settings.general",
            &["Installed.controls", "arrow.settings.uninstall"][..],
        ),
        (
            "arrow.settings.variables",
            &[
                "FOLDER_FOR_EVERYTHING_THAT_IS_DOWNLOADED.controls",
                "RELEASE_CHANNEL.controls",
                "SECONDS_BEFORE_A_REQUEST_IS_GIVEN_UP.controls",
                "ACCESS_TOKEN.controls",
            ],
        ),
        (
            "arrow.settings.version",
            &["Status.controls", "Following.controls"],
        ),
    ] {
        click(open.window, section);
        keep_their_place(controls, open.window);
    }
}

#[gpui::test]
async fn the_sentence_about_another_version_wraps(cx: &mut TestAppContext) {
    let open = OpenApp::on_a_dialog(STOPPED, ArrowDialog::Settings, cx).await;
    open.window
        .update(|_, cx| install_menu(cx, PicksFromTheMenu(ANOTHER_VERSION)));
    click(open.window, "arrow.settings.version");
    click(open.window, "arrow.settings.version.channel");
    assert!(is_shown(open.window, "arrow.settings.apply"));
    keep_their_place(&["Status.controls", "Channel.controls"], open.window);
}

#[gpui::test]
async fn a_long_extension_keeps_its_button_in_the_dialog(cx: &mut TestAppContext) {
    let extension = "github.com/acme/an-extension-with-a-name-that-is-longer-than-any-row@stable";
    let mut rig = shown(&[(GAME, None), (extension, Some(GAME))], json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::Extensions).await;
    keep_their_place(
        &["arrow.settings.uninstall.github.com/acme/an-extension-with-a-name-that-is-longer-than-any-row@stable"],
        rig.window,
    );
}
