use super::*;
use crate::domain::Extends;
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
    assert_eq!(
        (rig.posts(), rig.api.calls_to(Method::Delete, PATH)),
        (vec![], 0)
    );
}

#[tokio::test]
async fn the_extensions_of_an_app_leave_the_library_after_it() {
    const THEME: &str = "github.com/acme/theme@stable";
    const THEME_PATH: &str = "/v0/arrow/github.com%2Facme%2Ftheme%40stable";
    for (state, answer, asked) in [
        ("absent", 204, [PATH, THEME_PATH].as_slice()),
        ("ready", 204, &[PATH]),
        ("absent", 422, &[PATH]),
    ] {
        let rig = rig();
        rig.is_not_installed();
        let mut theme: Value = serde_json::from_str(ARROW_DETAIL).unwrap();
        theme["namespace"] = json!(THEME);
        theme["state"] = json!(state);
        rig.api.route(Method::Get, THEME_PATH, theme);
        rig.api
            .route(Method::Get, &format!("{THEME_PATH}/manifest"), manifest());
        rig.api.route_status(Method::Delete, THEME_PATH, 204, None);
        match answer {
            204 => rig.api.route_status(Method::Delete, PATH, 204, None),
            refused => rig.api.route_error(Method::Delete, PATH, refused, "needed"),
        }
        let app = ArrowCatalogRecord {
            namespace: GAME.into(),
            ..ArrowCatalogRecord::default()
        };
        let extension = ArrowCatalogRecord {
            namespace: THEME.into(),
            extends: Some(Extends {
                namespace: "github.com/acme/game".into(),
                extension_type: "theme".into(),
            }),
            ..ArrowCatalogRecord::default()
        };
        rig.arrows.set_catalog(&[app, extension]);
        let removed = rig.starts.remove_from_library(LOCAL_CONNECTION_ID, GAME);
        assert_eq!(removed.await.is_ok(), answer == 204);
        let calls = rig.api.calls().into_iter();
        let deleted = calls.filter(|call| call.method == Method::Delete);
        let deleted: Vec<String> = deleted.map(|call| call.path).collect();
        assert_eq!(deleted, asked, "{state} {answer}");
    }
}
