use super::*;

fn quiver_itself(rig: &Rig) {
    rig.change_detail(|detail| {
        detail["namespace"] = json!(format!("{QUIVER_DESKTOP_NAMESPACE}@stable"));
        detail["resolved_ref"] = json!("v1");
        detail["available"] = json!({"ref": "v2", "commit": "c"});
        detail.as_object_mut().unwrap().remove("methods");
    });
}

#[tokio::test]
async fn quiver_itself_is_updated_with_the_release_it_moves_to() {
    let rig = rig();
    quiver_itself(&rig);
    assert_eq!(rig.ask(Action::Install).await, StartAnswer::Sent);
    assert_eq!(rig.ask(Action::Update).await, StartAnswer::Sent);
    let sent = values(json!({
        "QUIVER_RELEASE_ASSET_URL": "https://example.test/q.tgz",
        "QUIVER_RELEASE_CHECKSUM": "ab12",
    }));
    assert_eq!(
        rig.posts(),
        [
            (format!("{RUN}/install"), sent.clone()),
            (format!("{RUN}/update"), sent)
        ]
    );
    let tags = [Some("v1".to_string()), Some("v2".to_string())];
    assert_eq!(*rig.release.asked.lock().unwrap(), tags);
}

#[tokio::test]
async fn without_its_release_quiver_is_not_updated() {
    let rig = rig();
    quiver_itself(&rig);
    let offline = ReleaseFailure {
        kind: ReleaseResolveErrorKind::Offline,
        detail: "no network".into(),
    };
    *rig.release.failure.lock().unwrap() = Some(offline.clone());
    assert_eq!(
        rig.ask(Action::Update).await,
        StartAnswer::ReleaseFailed(offline)
    );
    assert_eq!(rig.posts(), []);
}

#[tokio::test]
async fn another_arrow_needs_no_release_and_asks_nobody() {
    let rig = rig();
    for action in [Action::Install, Action::Reinstall, Action::Update] {
        assert_eq!(rig.ask(action).await, StartAnswer::Sent);
    }
    assert!(rig.release.asked.lock().unwrap().is_empty());
}
