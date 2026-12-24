use super::*;

fn manifest_that_reads_token() -> Value {
    let mut manifest = manifest();
    let step = |command: &str| {
        json!([{"type": "run", "title": "Run", "command": command,
                "elevated": false, "timeout": ""}])
    };
    manifest["targets"] = json!({"linux/amd64": {
        "requirements": {"cpu_cores": 1.0, "memory_gb": 1.0, "disk_gb": 1.0},
        "lifecycle": {
            "install": [], "update": [], "uninstall": [],
            "execute": step("serve --token ${TOKEN}"),
            "stop": step("halt --token ${TOKEN}")
        },
        "methods": null
    }});
    manifest
}

async fn refusing_rig() -> Rig {
    let secrets = MemorySecrets::default();
    let file = Arc::new(MemorySettingsFile::default());
    let rig = rig_with(SavedSettings::new(file, Arc::new(secrets.clone())));
    rig.api
        .route(Method::Get, PLATFORM, json!({"platform": "linux/amd64"}));
    rig.host
        .read_platform(&local_connection(), "linux/amd64")
        .await;
    rig.api.route(
        Method::Get,
        &format!("{PATH}/manifest"),
        manifest_that_reads_token(),
    );
    secrets.refuse();
    rig.saved
        .start_saving(LOCAL_CONNECTION_ID, GAME)
        .save(&token(), "new")
        .await
        .unwrap();
    rig
}

#[tokio::test]
async fn a_refused_secret_waits_for_the_run_that_reads_it() {
    let rig = refusing_rig().await;
    let backup = Action::Run("backup".into());
    for action in [Action::AddToLibrary, Action::Stop, backup] {
        assert_eq!(rig.ask(action).await, StartAnswer::Sent);
    }
    let sent = rig.agree(Action::Start, internet(&["GAME_PORT"])).await;
    assert_eq!(sent, StartAnswer::Sent);
    let run = |method: &str, pairs| (format!("{RUN}/{method}"), values(pairs));
    assert_eq!(
        rig.posts(),
        [
            run("stop", json!({"TOKEN": "new"})),
            run("backup", json!({"TOKEN": "new"})),
            run("execute", json!({"TOKEN": "new"})),
        ]
    );
    let name = SecretName::new(LOCAL_CONNECTION_ID, GAME, "TOKEN");
    assert!(!rig.saved.is_for_next_run(&name));
}

#[tokio::test]
async fn a_secret_typed_while_a_run_is_sent_waits_for_the_next_one() {
    let rig = refusing_rig().await;
    let saved = rig.saved.clone();
    rig.api
        .route_fn(Method::Post, &format!("{RUN}/execute"), move |_| {
            let saved = saved.clone();
            async move {
                saved
                    .start_saving(LOCAL_CONNECTION_ID, GAME)
                    .save(&token(), "newer")
                    .await
                    .unwrap();
                Ok(ApiResult {
                    status: 202,
                    data: None,
                })
            }
        });
    let sent = rig.agree(Action::Start, internet(&["GAME_PORT"])).await;
    assert_eq!(sent, StartAnswer::Sent);
    rig.ask(Action::Run("backup".into())).await;
    let run = |method: &str, token| (format!("{RUN}/{method}"), values(json!({"TOKEN": token})));
    assert_eq!(rig.posts(), [run("execute", "new"), run("backup", "newer")]);
}
