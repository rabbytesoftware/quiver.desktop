use crate::support::arrows::library;
use crate::support::checks::runs::run_of;
use crate::support::desktop::native_alert::{close, shown};
use crate::support::family::{Family, MAP, MAP_NAME, PARENT};

const WITHOUT_MAPS: &str = "ARROW.without-maps.md";
const REFUSED: [&str; 3] = [
    "Couldn't install E2E Small Map",
    "E2E Parent doesn't accept it: its type is unknown there.",
    "OK",
];

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_install_core_refuses_is_told_in_the_alert_and_leaves_nothing_behind() {
    let mut family = Family::launch("extension_refused").await;
    family.publish(WITHOUT_MAPS);
    family.install(PARENT).await;
    family.find_by_address(MAP, MAP_NAME).await;
    family.app.click("arrow.action.install").await;
    shown(&mut family.app, &REFUSED).await;
    family.app.shot("refused").await;
    family.wait_left(MAP).await;
    close(&mut family.app).await;

    family.app.gone("arrow.notice").await;
    family.app.gone(&format!("sidebar.row.{MAP}")).await;
    family.app.node("arrow.action.install").await;
    let kept = library(&family.core).await.into_iter();
    assert!(!kept.map(|(row, _)| row).any(|row| row == MAP));
    let map = run_of(&family.core, MAP).await;
    assert!(map["last_return"].is_null(), "the install began: {map}");
}
