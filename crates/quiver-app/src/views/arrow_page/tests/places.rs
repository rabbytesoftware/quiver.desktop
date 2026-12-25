use gpui::{Point, TestAppContext};
use quiver_state::core_api::FakeCoreApi;

use crate::views::arrow_page::testing::page_of;
use crate::views::showing::app_of_the_boards;

const NEAR: f32 = 1.0;
const NOT_INSTALLED: &str = "github.com/aetherforge/terraria-server";
const UNKNOWN: &str = "github.com/nobody/nothing";

type Place = (&'static str, [f32; 4]);

const PAGE: [Place; 16] = [
    ("arrow.hero", [0.0, 38.0, 1002.0, 280.5]),
    ("arrow.hero.banner", [440.9, 38.0, 561.1, 280.5]),
    ("arrow.action.install", [34.0, 226.8, 180.0, 44.0]),
    ("arrow.preview", [214.0, 226.8, 44.0, 44.0]),
    ("arrow.action.add-to-library", [268.0, 226.8, 44.0, 44.0]),
    ("arrow.open-inspect", [907.0, 332.5, 95.0, 28.0]),
    ("arrow.columns", [0.0, 394.5, 1002.0, 843.0]),
    ("arrow.readme", [0.0, 394.5, 618.0, 702.0]),
    ("arrow.side-card", [662.0, 394.5, 340.0, 641.9]),
    ("arrow.version.channel", [902.0, 436.5, 80.0, 28.0]),
    ("arrow.maintainers", [662.0, 514.5, 340.0, 109.0]),
    ("arrow.network", [662.0, 623.5, 340.0, 107.0]),
    ("arrow.requirements", [662.0, 730.5, 340.0, 135.0]),
    ("arrow.runs-on", [662.0, 865.5, 340.0, 72.3]),
    ("arrow.links", [662.0, 937.8, 340.0, 94.6]),
    ("arrow.link.1", [682.0, 999.6, 72.0, 16.8]),
];
const MISSING: [Place; 3] = [
    ("arrow.missing.label", [0.0, 114.0, 63.0, 12.0]),
    ("arrow.missing.title", [0.0, 136.0, 320.5, 88.0]),
    ("arrow.missing.discover", [0.0, 260.0, 142.0, 36.0]),
];

async fn assert_places(
    arrow: &str,
    expected: &[Place],
    cx: &mut TestAppContext,
) {
    let app = app_of_the_boards(cx).await;
    let mut rig = page_of(app, FakeCoreApi::new(), arrow, cx);
    rig.in_a_window_of(1384.0);
    let mut bounds = |id| {
        rig.window
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("no {id}"))
    };
    let Point { x, y } = bounds("arrow.back").origin;
    let found: Vec<Place> = expected
        .iter()
        .map(|(id, _)| {
            let place = bounds(id);
            let sides = [
                place.left() - x,
                place.top() - y,
                place.size.width,
                place.size.height,
            ];
            (*id, sides.map(f32::from))
        })
        .collect();
    let is_near = |(found, wanted): (&Place, &Place)| {
        let sides = found.1.iter().zip(wanted.1);
        sides
            .into_iter()
            .all(|(side, wanted)| (side - wanted).abs() < NEAR)
    };
    let apart: Vec<_> = found
        .iter()
        .zip(expected)
        .filter(|pair| !is_near(*pair))
        .collect();
    assert!(apart.is_empty(), "{apart:#?}");
}

#[gpui::test]
async fn everything_on_the_page_stands_where_it_is_designed(cx: &mut TestAppContext) {
    assert_places(NOT_INSTALLED, &PAGE, cx).await;
}

#[gpui::test]
async fn what_is_said_of_an_unknown_arrow_stands_where_it_is_designed(cx: &mut TestAppContext) {
    assert_places(UNKNOWN, &MISSING, cx).await;
}
