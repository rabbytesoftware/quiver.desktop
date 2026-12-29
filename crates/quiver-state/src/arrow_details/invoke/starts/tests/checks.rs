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
    rig.starts_with("serve ${GAME_PORT} ${QUERY_PORT}");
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
    rig.starts_with("serve ${GAME_PORT} ${QUERY_PORT}");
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
async fn a_method_that_uses_no_port_asks_nothing() {
    let rig = rig();
    assert_eq!(
        rig.ask(Action::Run("backup".into())).await,
        StartAnswer::Sent
    );
    rig.starts_with("serve");
    assert_eq!(rig.ask(Action::Start).await, StartAnswer::Sent);
}

#[tokio::test]
async fn a_start_asks_for_the_services_too_and_an_install_does_not() {
    const DATABASE: &str = "github.com/acme/database@stable";
    const SERVICE: &str = "/v0/arrow/github.com%2Facme%2Fdatabase%40stable";
    const TOOL: &str = "github.com/acme/tool@stable";
    let rig = rig();
    let needed = json!({"namespace": GAME, "dependencies": [
        {"namespace": TOOL, "type": "tool"},
        {"namespace": DATABASE, "type": "service"},
        {"namespace": "github.com/acme/gone", "type": "service"}
    ]});
    rig.api
        .route(Method::Get, &format!("{PATH}/dependencies"), needed);
    let mut database: Value = serde_json::from_str(ARROW_DETAIL).unwrap();
    database["namespace"] = json!(DATABASE);
    database["name"] = json!("Database");
    rig.api.route(Method::Get, SERVICE, database);
    let own = manifest_starting_with("listen ${QUERY_PORT}");
    rig.api
        .route(Method::Get, &format!("{SERVICE}/manifest"), own);

    let StartAnswer::AskConsent(asked) = rig.ask(Action::Start).await else {
        panic!("nothing was asked");
    };
    let query = ConsentPermission {
        arrow: DATABASE.into(),
        ..internet(&["QUERY_PORT"]).remove(0)
    };
    let game = internet(&["GAME_PORT"]).remove(0);
    assert_eq!(asked.permissions, [game, query]);
    let services: Vec<_> = asked.groups.iter().map(|it| it.service.clone()).collect();
    assert_eq!(services, [None, Some("Database".into())]);

    rig.is_not_installed();
    assert_eq!(rig.ask(Action::Install).await, StartAnswer::Sent);
    assert_eq!(rig.api.calls_to(Method::Get, SERVICE), 1);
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
