use super::*;

const CHANNELS: &str = "/v0/arrow/github.com%2Facme%2Fgame/channels";
const SWITCH: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable/switch";

const PLATFORM: &str = "/v0/system/platform";
const HOST: &str = "linux/amd64";

fn asked(
    tag: &str,
    platform: &str,
) -> (Option<String>, String) {
    (Some(tag.into()), platform.into())
}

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
    let tags = ["v1", "v2"].map(|tag| asked(tag, HOST));
    assert_eq!(*rig.release.asked.lock().unwrap(), tags);
}

fn quiver_that_is(
    state: &str,
    rig: &Rig,
) {
    let own = format!("{QUIVER_DESKTOP_NAMESPACE}@stable");
    rig.change_detail(|detail| {
        detail["namespace"] = json!(own);
        detail["state"] = json!(state);
        detail["active_run"] = json!(null);
        detail.as_object_mut().unwrap().remove("methods");
    });
    rig.api.route(
        Method::Get,
        CHANNELS,
        json!({"channels": [
            {"name": "stable", "kind": "ordered", "latest": "v2", "members": ["v2", "v1"]},
            {"name": "beta", "kind": "ordered", "latest": "beta-3", "members": ["beta-3"]},
        ]}),
    );
    rig.api
        .route_status(Method::Post, SWITCH, 202, Some(json!({"job_id": "job-1"})));
}

#[tokio::test]
async fn quiver_itself_is_switched_with_the_release_the_channel_or_the_version_names() {
    let rig = rig();
    quiver_that_is("ready", &rig);
    for to in ["beta", "v1"] {
        let switch = Action::Switch { to: to.into() };
        assert_eq!(rig.ask(switch).await, StartAnswer::Sent);
    }
    let tags = ["beta-3", "v1"].map(|tag| asked(tag, HOST));
    assert_eq!(*rig.release.asked.lock().unwrap(), tags);
    let sent = |selector: &str| {
        let release = json!({
            "QUIVER_RELEASE_ASSET_URL": "https://example.test/q.tgz",
            "QUIVER_RELEASE_CHECKSUM": "ab12",
        });
        let body = json!({"selector": selector, "variables": release});
        (SWITCH.to_string(), Some(body))
    };
    assert_eq!(rig.posts(), ["beta", "v1"].map(sent));
}

#[tokio::test]
async fn quiver_that_is_not_installed_changes_its_channel_without_a_release() {
    let rig = rig();
    quiver_that_is("absent", &rig);
    let switch = Action::Switch { to: "beta".into() };
    assert_eq!(rig.ask(switch).await, StartAnswer::Sent);
    assert!(rig.release.asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn quiver_stays_where_it_is_when_its_channels_cannot_be_read() {
    let rig = rig();
    quiver_that_is("ready", &rig);
    rig.api.route_error(Method::Get, CHANNELS, 500, "boom");
    let switch = Action::Switch { to: "beta".into() };
    let StartAnswer::ReleaseFailed(failure) = rig.ask(switch).await else {
        panic!("a release that wasn't found");
    };
    assert_eq!(failure.kind, ReleaseResolveErrorKind::Http);
    assert_eq!(rig.posts(), []);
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

#[tokio::test]
async fn the_release_is_the_one_for_the_host_that_runs_the_steps() {
    for platform in ["linux/amd64", "windows/amd64", "linux/arm64"] {
        let rig = rig();
        quiver_itself(&rig);
        rig.api
            .route(Method::Get, PLATFORM, json!({"platform": platform}));
        assert_eq!(rig.ask(Action::Update).await, StartAnswer::Sent);
        let release = rig.release.asked.lock().unwrap().clone();
        assert_eq!(release, [asked("v2", platform)]);
    }
}

#[tokio::test]
async fn a_host_that_does_not_say_its_platform_gets_no_release() {
    let rig = rig();
    quiver_itself(&rig);
    rig.api
        .route_error(Method::Get, PLATFORM, 404, "404 page not found");
    let StartAnswer::ReleaseFailed(failure) = rig.ask(Action::Update).await else {
        panic!("a release for an unknown computer");
    };
    assert_eq!(failure.kind, ReleaseResolveErrorKind::Http);
    assert!(rig.release.asked.lock().unwrap().is_empty());
    assert_eq!(rig.posts(), []);
}
