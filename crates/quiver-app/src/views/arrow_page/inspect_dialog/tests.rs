use gpui::TestAppContext;
use quiver_state::core_api::Method;
use quiver_ui::install_menu;
use serde_json::json;

use super::*;
use crate::model::ArrowDialog;
use crate::views::arrow_page::testing::{path_of, shown, Rig};
use crate::views::open_app::{OpenApp, Place, Rows};
use crate::views::starting::testing::{press, wait_for, PicksTheLast, GAME};

async fn inspecting(cx: &mut TestAppContext) -> (Rig<'_>, Entity<InspectDialog>) {
    let rig = shown(&[(GAME, None)], json!({}), cx).await;
    rig.window.update(|_, cx| open(&rig.arrow, cx));
    rig.window.run_until_parked();
    let dialog = rig.app.read_with(rig.window, |model, _| {
        let shown = model.modals.views().last().cloned();
        shown.unwrap().downcast::<InspectDialog>().unwrap()
    });
    (rig, dialog)
}

#[gpui::test]
async fn the_manifest_is_read_when_it_is_first_looked_at(cx: &mut TestAppContext) {
    let (rig, dialog) = inspecting(cx).await;
    let path = format!("{}/manifest", path_of(GAME));
    let before = rig.core.calls_to(Method::Get, &path);
    for tab in [Tab::Manifest, Tab::WhatItDoes, Tab::Manifest] {
        press(rig.window, tab.id());
        dialog.read_with(rig.window, |dialog, _| assert_eq!(dialog.tab, tab));
    }
    let manifest = dialog.read_with(rig.window, |dialog, _| dialog.manifest.clone().unwrap());
    wait_for(&manifest, rig.window, |manifest| manifest.has_lines()).await;
    assert_eq!(rig.core.calls_to(Method::Get, &path), before + 1);
}

#[gpui::test]
async fn another_platform_is_shown_when_it_is_picked(cx: &mut TestAppContext) {
    let (rig, dialog) = inspecting(cx).await;
    rig.window.update(|_, cx| install_menu(cx, PicksTheLast));
    press(rig.window, "arrow.inspect.platform");
    let shown = dialog.read_with(rig.window, |dialog, _| dialog.inspected.clone().unwrap());
    let line = shown.groups.iter().find(|group| group.method == "execute");
    let line = line.and_then(|group| group.rows[0].line.clone());
    assert_eq!(shown.platform, "windows/amd64");
    assert_eq!(line.as_deref(), Some("serve.exe ${NAME}"));
}

#[gpui::test]
async fn it_closes_when_another_host_is_shown(cx: &mut TestAppContext) {
    let (rig, _) = inspecting(cx).await;
    rig.app
        .read_with(rig.window, |model, _| model.services.host.enter("studio"));
    wait_for(&rig.app, rig.window, |model| !model.modals.is_open(INSPECT)).await;
}

#[gpui::test]
async fn the_header_the_tabs_and_the_steps_stand_where_they_are_designed(cx: &mut TestAppContext) {
    let places: [Place; 3] = [
        ("arrow.inspect", [342.0, 44.0, 700.0, 700.0]),
        ("arrow.inspect.tabs", [342.0, 194.0, 700.0, 45.2]),
        ("art-header.name", [368.0, 108.7, 348.0, 36.0]),
    ];
    let rows: [Rows; 1] = [("When you install it.group", [261.2, 21.0])];
    let arrow = "github.com/rabbyte/minecraft";
    let mut open = OpenApp::on_a_dialog(arrow, ArrowDialog::Inspect, cx).await;
    assert_eq!(open.places(&places), places);
    assert_eq!(open.rows(&rows), rows);
}

#[gpui::test]
async fn the_platforms_stand_under_the_name_where_they_are_designed(cx: &mut TestAppContext) {
    let rows: [Rows; 3] = [
        ("art-header.source", [58.0, 46.2]),
        ("art-header.name", [110.2, 36.0]),
        ("arrow.inspect.platform", [158.2, 28.0]),
    ];
    let arrow = "github.com/rabbyte/a-very-long-repository-name-for-one-arrow";
    let mut open = OpenApp::on_a_dialog(arrow, ArrowDialog::Inspect, cx).await;
    assert_eq!(open.rows(&rows), rows);
}
