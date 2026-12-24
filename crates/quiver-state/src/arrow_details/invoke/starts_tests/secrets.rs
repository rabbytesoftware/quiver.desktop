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

#[tokio::test]
async fn a_refused_secret_waits_for_the_run_that_reads_it() {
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
        .save(LOCAL_CONNECTION_ID, GAME, &token(), "new")
        .await
        .unwrap();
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
