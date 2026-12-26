use super::*;
use crate::queries::keys::arrow_detail_key;

#[tokio::test]
async fn an_arrow_leaves_the_library_of_its_host_only() {
    let rig = rig();
    rig.is_not_installed();
    rig.api.route_status(Method::Delete, PATH, 204, None);
    let key = arrow_detail_key(GAME);
    let before = rig.starts.queries.epoch(&key);
    let removed = rig.starts.remove_from_library(LOCAL_CONNECTION_ID, GAME);
    assert_eq!(removed.await, Ok(()));
    assert_eq!(rig.starts.queries.epoch(&key), before + 1);
    let elsewhere = rig.starts.remove_from_library("another", GAME);
    assert_eq!(elsewhere.await, Err(Error::HostChanged));
    assert_eq!(rig.api.calls_to(Method::Delete, PATH), 1);
}

#[tokio::test]
async fn an_arrow_installed_or_unread_meanwhile_stays_in_the_library() {
    let rig = rig();
    rig.api.route_status(Method::Delete, PATH, 204, None);
    let leave = || rig.starts.remove_from_library(LOCAL_CONNECTION_ID, GAME);
    for state in ["ready", "outdated", "installing", "running", "detached"] {
        rig.change_detail(|detail| detail["state"] = json!(state));
        assert_eq!(leave().await, Err(Error::StillInstalled), "{state}");
    }
    refuse(&rig, Method::Get, PATH);
    assert!(leave().await.is_err());
    assert_eq!(rig.api.calls_to(Method::Delete, PATH), 0);
}

#[tokio::test]
async fn an_arrow_that_has_left_already_is_no_failure_of_its_removal() {
    let rig = rig();
    rig.change_detail(|detail| {
        detail["state"] = json!("absent");
        detail["user_installed"] = json!(false);
    });
    let host = LOCAL_CONNECTION_ID;
    assert_eq!(rig.starts.remove_from_library(host, GAME).await, Ok(()));
    assert_eq!(rig.starts.has_left(host, GAME).await, Ok(true));
    let uninstalled = rig.starts.uninstall(host, GAME).await;
    assert_eq!(uninstalled, Ok(RemovalAnswer::Gone));
    assert_eq!(rig.starts.tries().failed(host, GAME), None);
    assert_eq!(
        (rig.posts(), rig.api.calls_to(Method::Delete, PATH)),
        (vec![], 0)
    );
}
