use gpui::{px, TestAppContext};
use quiver_state::core_api::Method;
use quiver_state::saved_settings::in_memory_settings;
use serde_json::json;

use super::ALONE;
use crate::views::arrow_page::testing::{app_with, page_of, path_of, PageRig};
use crate::views::starting::testing::{wait_for, GAME};

const EVERY_KIND: &str = "# One\n\ntext\n\n## Two\n\n- a\n- b\n  - c\n\n### Three\n\n```sh\nrun\nstop\n```\n\n| a | b |\n| - | - |\n| c | d |\n\nend";
const KINDS: [(&str, f32, f32); 8] = [
    ("arrow.readme.0", 0.0, 22.5),
    ("arrow.readme.1", 32.5, 22.0),
    ("arrow.readme.2", 78.5, 20.0),
    ("arrow.readme.3", 108.5, 66.0),
    ("arrow.readme.4", 198.5, 17.5),
    ("arrow.readme.5", 226.0, 58.5),
    ("arrow.readme.6", 294.5, 63.0),
    ("arrow.readme.7", 367.5, 22.0),
];

async fn page_with<'a>(
    readme: &str,
    cx: &'a mut TestAppContext,
) -> PageRig<'a> {
    let (app, core) = app_with(in_memory_settings(), &ALONE, json!({}), cx).await;
    let path = format!("{}/readme", path_of(GAME));
    let answer = json!({ "namespace": GAME, "readme": readme });
    core.route(Method::Get, &path, answer);
    let rig = page_of(app, core, GAME, cx);
    wait_for(&rig.arrow(), rig.window, |arrow| {
        arrow.page().is_some_and(|page| page.readme.is_some())
    })
    .await;
    rig.window.run_until_parked();
    rig
}

#[gpui::test]
async fn every_kind_of_block_has_its_height_and_its_room(cx: &mut TestAppContext) {
    let rig = page_with(EVERY_KIND, cx).await;
    let mut bounds = |id| rig.window.debug_bounds(id).unwrap();
    let top = bounds("arrow.readme").top();
    let shown = KINDS.map(|(id, ..)| {
        let block = bounds(id);
        (
            id,
            f32::from(block.top() - top),
            f32::from(block.size.height),
        )
    });
    assert_eq!(shown, KINDS);
}

#[gpui::test]
async fn the_columns_end_where_the_readme_ends(cx: &mut TestAppContext) {
    let readme = [EVERY_KIND; 4].join("\n\n");
    let mut rig = page_with(&readme, cx).await;
    for width in [1440.0, 1280.0] {
        rig.in_a_window_of(width);
        let mut bounds = |id| rig.window.debug_bounds(id).unwrap();
        let (columns, text) = (bounds("arrow.columns"), bounds("arrow.readme"));
        assert!(
            (columns.bottom() - text.bottom()).abs() < px(1.0),
            "{width}"
        );
    }
}
