use super::*;

#[tokio::test]
async fn a_start_that_opens_a_port_asks_before_anything_is_sent() {
    let rig = rig();
    let asked = question(
        Action::Start,
        "GAME_PORT",
        PortProtocol::Udp,
        internet(&["GAME_PORT"]),
    );
    assert_eq!(rig.ask(Action::Start).await, asked);
    assert_eq!(rig.ask(Action::Start).await, asked);
    assert_eq!(rig.posts(), []);
}

#[tokio::test]
async fn a_yes_is_remembered_and_only_a_new_port_asks_again() {
    let rig = rig();
    let agreed = rig.agree(Action::Start, internet(&["GAME_PORT"])).await;
    assert_eq!(agreed, StartAnswer::Sent);
    assert_eq!(rig.ask(Action::Start).await, StartAnswer::Sent);
    assert_eq!(rig.ask(Action::Update).await, StartAnswer::Sent);
    assert_eq!(
        rig.ask(Action::Start).await,
        question(
            Action::Start,
            "QUERY_PORT",
            PortProtocol::Tcp,
            internet(&["GAME_PORT", "QUERY_PORT"]),
        )
    );
}

#[tokio::test]
async fn an_answer_about_one_port_does_not_cover_another_that_came_since() {
    let rig = rig();
    assert_eq!(rig.ask(Action::Update).await, StartAnswer::Sent);
    assert_eq!(
        rig.agree(Action::Start, internet(&["GAME_PORT"])).await,
        question(
            Action::Start,
            "QUERY_PORT",
            PortProtocol::Tcp,
            internet(&["GAME_PORT", "QUERY_PORT"]),
        )
    );
}

#[tokio::test]
async fn a_method_without_consent_and_an_older_host_ask_nothing() {
    let rig = rig();
    assert_eq!(
        rig.ask(Action::Run("backup".into())).await,
        StartAnswer::Sent
    );
    rig.change_detail(|detail| {
        detail.as_object_mut().unwrap().remove("methods");
    });
    assert_eq!(rig.ask(Action::Start).await, StartAnswer::Sent);
}

fn made_for_windows(rig: &Rig) {
    let mut manifest = manifest();
    manifest["targets"] = json!({"windows/amd64": {
        "requirements": {"cpu_cores": 1, "memory_gb": 1, "disk_gb": 1},
        "lifecycle": {"install": [], "update": [], "execute": [], "stop": [], "uninstall": []},
        "methods": {}
    }});
    rig.api
        .route(Method::Get, &format!("{PATH}/manifest"), manifest);
}

#[tokio::test]
async fn an_arrow_without_a_build_for_the_host_is_never_installed() {
    for user_installed in [false, true] {
        let rig = rig();
        made_for_windows(&rig);
        rig.change_detail(|detail| {
            detail["user_installed"] = json!(user_installed);
            detail["available"] = Value::Null;
        });
        rig.host
            .read_platform(&local_connection(), "plan9/mips")
            .await;
        let refused = StartAnswer::OtherPlatform(rig.host.platform().unwrap());
        assert_eq!(rig.ask(Action::Install).await, refused);
        assert_eq!(rig.ask(Action::Reinstall).await, refused);
        assert_eq!(rig.posts(), []);
    }
}

#[tokio::test]
async fn an_arrow_with_a_release_ahead_is_left_to_core() {
    let rig = rig();
    made_for_windows(&rig);
    rig.change_detail(|detail| {
        detail["available"] = json!({"ref": "v3", "commit": "c0ffee"});
    });
    rig.host
        .read_platform(&local_connection(), "plan9/mips")
        .await;
    assert_eq!(rig.ask(Action::Install).await, StartAnswer::Sent);
}

#[tokio::test]
async fn an_arrow_for_another_platform_asks_before_it_is_added() {
    let rig = rig();
    made_for_windows(&rig);
    rig.change_detail(|detail| {
        detail["user_installed"] = json!(false);
        detail["available"] = Value::Null;
    });
    rig.host
        .read_platform(&local_connection(), "plan9/mips")
        .await;
    assert_eq!(
        rig.ask(Action::AddToLibrary).await,
        StartAnswer::OtherPlatform(rig.host.platform().unwrap())
    );
    let anyway = StartRequest {
        platform_check: PlatformCheck::Accepted,
        ..StartRequest::new(LOCAL_CONNECTION_ID, GAME, Action::AddToLibrary)
    };
    assert_eq!(rig.starts.start(&anyway).await.unwrap(), StartAnswer::Sent);
}

#[tokio::test]
async fn an_extension_without_its_app_leads_to_the_app() {
    let rig = rig();
    rig.change_detail(|detail| {
        detail["extends"] = json!("github.com/char2cs/crowbar");
        detail["extension_type"] = json!("theme");
    });
    let parent = StartAnswer::OpenParent("github.com/char2cs/crowbar".into());
    assert_eq!(rig.ask(Action::Install).await, parent);
    assert_eq!(rig.posts(), []);

    rig.api
        .route_fn(Method::Post, &format!("{RUN}/backup"), |_| async {
            Err(ApiError {
                code: Some("extension_parent_missing".into()),
                ..ApiError::new("its app is not installed", 422)
            })
        });
    assert_eq!(rig.ask(Action::Run("backup".into())).await, parent);
}
