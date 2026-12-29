use gpui::{px, Bounds, Pixels, TestAppContext, VisualTestContext};
use quiver_state::domain::{DownloadJob, DownloadStage, LOCAL_CONNECTION_ID};

use super::super::super::testing::{open, OTHER};

const TOTAL: u64 = 100;
const NAME: f32 = 16.0;
const LINE: f32 = 13.0;
const PARTS: [&str; 3] = [
    "sidebar.row.github.com/acme/other",
    "sidebar.row.github.com/acme/other.picture",
    "sidebar.row.github.com/acme/other.name",
];

fn job(
    stage: DownloadStage,
    received: u64,
) -> DownloadJob {
    DownloadJob {
        id: "job".into(),
        namespace: OTHER.into(),
        stage,
        position: Some(0),
        received,
        total: Some(TOTAL),
        ..DownloadJob::default()
    }
}

fn places(cx: &mut VisualTestContext) -> [Bounds<Pixels>; 3] {
    PARTS.map(|part| cx.debug_bounds(part).expect(part))
}

#[gpui::test]
async fn nothing_moves_while_the_line_of_a_job_goes_on(cx: &mut TestAppContext) {
    use DownloadStage::{Downloading, Installing, Paused, Waiting};
    let (app, _, cx) = open(cx).await;
    let [row, picture, name] = places(cx);
    assert_eq!(name.size.height, px(NAME));
    let mut at_work = None;
    for now in [
        job(Waiting, 0),
        job(Downloading, 5),
        job(Paused, 5),
        job(Downloading, TOTAL),
        job(Installing, TOTAL),
    ] {
        let told = format!("{now:?}");
        app.read_with(cx, |app, _| {
            app.services.downloads.show(LOCAL_CONNECTION_ID, vec![now]);
        });
        cx.run_until_parked();
        let places = places(cx);
        assert_eq!([places[0], places[1]], [row, picture], "{told}");
        assert_eq!(places[2].size.height, px(NAME + LINE), "{told}");
        assert_eq!(*at_work.get_or_insert(places), places, "{told}");
    }
}
