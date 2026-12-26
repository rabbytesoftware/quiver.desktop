use super::*;
use crate::namespace::is_row_of;

#[test]
fn a_job_of_a_version_that_is_gone_has_the_look_of_another_row_of_its_arrow() {
    let update = DownloadJob {
        target_ref: "v1.4.0".into(),
        namespace: "crowbar@v1.4.0".into(),
        ..job("before", DownloadStage::Done, None)
    };
    let nightly = ArrowEntry {
        namespace: "crowbar@nightly".into(),
        name: "Crowbar".into(),
        icon: Some("icon.png".into()),
        banner: Some("banner.png".into()),
        ..ArrowEntry::default()
    };
    let drawn = |rows: &[ArrowEntry]| {
        let jobs = with_jobs(vec![update.clone()]);
        let row = |named: &str| {
            let mut rows = rows.iter();
            rows.find(|row| is_row_of(&row.namespace, named)).cloned()
        };
        downloads_page(&jobs, row).finished[0].tile.clone()
    };
    let unknown = TileInput {
        version: "v1.4.0".into(),
        opens: "crowbar@v1.4.0".into(),
        ..TileInput::arrow("crowbar@v1.4.0", "crowbar")
    };
    assert_eq!(drawn(&[]), unknown);
    let dressed = TileInput {
        name: "Crowbar".into(),
        icon: nightly.icon.clone(),
        banner: nightly.banner.clone(),
        ..unknown
    };
    assert_eq!(drawn(&[nightly]), dressed);
}
