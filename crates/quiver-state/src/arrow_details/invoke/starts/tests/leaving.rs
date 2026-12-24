use super::*;

#[tokio::test]
async fn an_arrow_leaves_the_library_of_its_host_only() {
    let rig = rig();
    rig.is_not_installed();
    rig.api.route_status(Method::Delete, PATH, 204, None);
    let removed = rig.starts.remove_from_library(LOCAL_CONNECTION_ID, GAME);
    assert_eq!(removed.await, Ok(()));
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
