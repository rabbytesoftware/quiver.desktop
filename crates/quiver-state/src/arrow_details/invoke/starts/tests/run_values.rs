use std::pin::pin;

use futures_util::future::FutureExt;

use super::*;

#[tokio::test]
async fn a_run_carries_the_saved_values() {
    let rig = rig();
    rig.save(GAME, &variable("GAME_PORT", "number", false), "25565")
        .await;
    rig.save(GAME, &token(), "hunter2").await;
    rig.ask(Action::Run("backup".into())).await;
    let sent = values(json!({"GAME_PORT": "25565", "TOKEN": "hunter2"}));
    assert_eq!(rig.posts(), [(format!("{RUN}/backup"), sent)]);
}

#[tokio::test]
async fn a_run_right_after_a_switch_carries_the_values_that_moved() {
    let rig = rig();
    rig.save("game@old", &token(), "hunter2").await;
    rig.saved
        .move_to(LOCAL_CONNECTION_ID, "game@old", GAME)
        .unwrap();
    rig.ask(Action::Run("backup".into())).await;
    let sent = values(json!({"TOKEN": "hunter2"}));
    assert_eq!(rig.posts(), [(format!("{RUN}/backup"), sent)]);
}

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

const OTHER: &str = "github.com/acme/other@stable";

#[tokio::test]
async fn an_open_question_about_another_arrow_delays_nothing() {
    let (rig, secrets) = silent_rig(KeychainLimits::default());
    rig.save(OTHER, &token(), "one").await;
    let question = next_question(&secrets);
    let saved = rig.saved.clone();
    let other = tokio::spawn(async move {
        let variables = [token()];
        saved
            .values_for_run(LOCAL_CONNECTION_ID, OTHER, &variables)
            .await
    });
    question.is_open.await.unwrap();
    rig.starts.start(&backup()).await.unwrap();
    rig.save(GAME, &token(), "hunter2").await;
    rig.starts.start(&backup()).await.unwrap();
    rig.ask(Action::Stop).await;
    uninstall(&rig).await;
    let with_token = || json!({"TOKEN": "hunter2"});
    assert_eq!(
        rig.posts(),
        [
            sent("backup", json!({})),
            sent("backup", with_token()),
            sent("stop", with_token()),
            sent("uninstall", with_token()),
        ]
    );
    question.answer.send(()).unwrap();
    let expected = [("TOKEN".to_string(), "one".to_string())].into();
    assert_eq!(other.await.unwrap(), Ok(expected));
}

#[tokio::test]
async fn an_open_question_of_the_clean_up_delays_nothing() {
    let (rig, secrets) = filled_rig(KeychainLimits::default()).await;
    rig.save(OTHER, &token(), "one").await;
    rig.saved.clean_up(LOCAL_CONNECTION_ID).await.unwrap();
    let question = next_question(&secrets);
    rig.saved.forget(LOCAL_CONNECTION_ID, OTHER).unwrap();
    let cleaned = rig.saved.clean_up(LOCAL_CONNECTION_ID);
    question.is_open.await.unwrap();
    rig.starts.start(&backup()).await.unwrap();
    rig.ask(Action::Stop).await;
    let all = || json!({"GAME_PORT": "25565", "TOKEN": "hunter2"});
    assert_eq!(rig.posts(), [sent("backup", all()), sent("stop", all())]);
    question.answer.send(()).unwrap();
    cleaned.await.unwrap();
}

#[tokio::test]
async fn a_stop_and_an_uninstall_go_without_a_secret_that_does_not_come() {
    let (rig, secrets) = filled_rig(NOT_AT_ALL).await;
    let question = next_question(&secrets);
    rig.ask(Action::Stop).await;
    uninstall(&rig).await;
    let ordinary = || json!({"GAME_PORT": "25565"});
    let without = [sent("stop", ordinary()), sent("uninstall", ordinary())];
    assert_eq!(rig.posts(), without);
    question.answer.send(()).unwrap();
}

#[tokio::test]
async fn a_run_whose_secret_does_not_come_says_so_and_is_never_sent_later() {
    let (rig, secrets) = filled_rig(NOT_AT_ALL).await;
    let question = next_question(&secrets);
    let silent = Error::KeychainSilent {
        namespace: GAME.into(),
    };
    assert_eq!(rig.starts.start(&backup()).await, Err(silent));
    question.answer.send(()).unwrap();
    let variables = [token()];
    let answered = rig
        .saved
        .values_for_run(LOCAL_CONNECTION_ID, GAME, &variables)
        .await;
    let expected = [("TOKEN".to_string(), "hunter2".to_string())].into();
    assert_eq!(answered, Ok(expected));
    assert_eq!(rig.posts(), []);
}

#[tokio::test]
async fn the_same_click_while_a_run_waits_is_one_request() {
    let (rig, secrets) = filled_rig(ONLY_TO_RUN).await;
    let question = next_question(&secrets);
    let click = backup();
    let answers = tokio::join!(rig.starts.start(&click), rig.starts.start(&click), async {
        question.is_open.await.unwrap();
        question.answer.send(()).unwrap();
    });
    let both = (Ok(StartAnswer::Sent), Ok(StartAnswer::UnderWay));
    assert_eq!((answers.0, answers.1), both);
    let all = json!({"GAME_PORT": "25565", "TOKEN": "hunter2"});
    assert_eq!(rig.posts(), [sent("backup", all)]);
}

async fn leave(rig: &Rig) {
    rig.starts
        .remove_from_library(LOCAL_CONNECTION_ID, GAME)
        .await
        .ok();
}

#[tokio::test]
async fn a_run_that_waits_goes_on_after_a_quick_stop_and_the_same_click_again() {
    let (rig, secrets) = filled_rig(ONLY_TO_RUN).await;
    let question = next_question(&secrets);
    let click = backup();
    let stop = request(Action::Stop);
    let then = async {
        question.is_open.await.unwrap();
        let (_, again) = tokio::join!(rig.starts.start(&stop), rig.starts.start(&click));
        question.answer.send(()).unwrap();
        again
    };
    let answers = tokio::join!(rig.starts.start(&click), then);
    assert_eq!(answers, (Ok(StartAnswer::Sent), Ok(StartAnswer::UnderWay)));
    let posts = [
        sent("stop", json!({"GAME_PORT": "25565"})),
        sent("backup", json!({"GAME_PORT": "25565", "TOKEN": "hunter2"})),
    ];
    assert_eq!(rig.posts(), posts);
}

#[tokio::test]
async fn leaving_the_library_replaces_a_run_that_waits() {
    let (rig, secrets) = filled_rig(ONLY_TO_RUN).await;
    let question = next_question(&secrets);
    let click = backup();
    let then = async {
        question.is_open.await.unwrap();
        rig.is_not_installed();
        leave(&rig).await;
        question.answer.send(()).unwrap();
    };
    let (answer, ()) = tokio::join!(rig.starts.start(&click), then);
    let replaced = Error::Replaced {
        namespace: GAME.into(),
    };
    assert_eq!(answer, Err(replaced));
    assert_eq!(rig.posts(), []);
}

#[tokio::test]
async fn another_click_replaces_a_run_that_waits() {
    for (action, method) in [(Some(Action::Stop), "stop"), (None, "uninstall")] {
        let (rig, secrets) = filled_rig(ONLY_TO_RUN).await;
        let question = next_question(&secrets);
        let click = backup();
        let then = async {
            question.is_open.await.unwrap();
            click_end(&rig, action).await;
            question.answer.send(()).unwrap();
        };
        let (answer, ()) = tokio::join!(rig.starts.start(&click), then);
        let replaced = Error::Replaced {
            namespace: GAME.into(),
        };
        assert_eq!(answer, Err(replaced));
        let only = sent(method, json!({"GAME_PORT": "25565"}));
        assert_eq!(rig.posts(), [only]);
    }
}

#[tokio::test]
async fn a_second_click_on_uninstall_is_under_way_already() {
    let (rig, secrets) = filled_rig(KeychainLimits::default()).await;
    let question = next_question(&secrets);
    let click = || rig.starts.uninstall(LOCAL_CONNECTION_ID, GAME);
    let answers = tokio::join!(click(), click(), async {
        question.is_open.await.unwrap();
        question.answer.send(()).unwrap();
    });
    let both = (Ok(RemovalAnswer::Started), Ok(RemovalAnswer::UnderWay));
    assert_eq!((answers.0, answers.1), both);
    let all = json!({"GAME_PORT": "25565", "TOKEN": "hunter2"});
    assert_eq!(rig.posts(), [sent("uninstall", all)]);
}

#[tokio::test]
async fn a_start_after_a_stop_is_not_lost_with_the_start_before_it() {
    let (rig, secrets) = filled_rig(ONLY_TO_RUN).await;
    let question = next_question(&secrets);
    let click = backup();
    let mut first = pin!(rig.starts.start(&click));
    tokio::select! {
        answer = first.as_mut() => panic!("it didn't wait for the keychain: {answer:?}"),
        is_open = question.is_open => is_open.unwrap(),
    }
    rig.ask(Action::Stop).await;
    let replaced = Error::Replaced {
        namespace: GAME.into(),
    };
    assert_eq!(first.as_mut().now_or_never(), Some(Err(replaced)));
    let answer = async { question.answer.send(()).unwrap() };
    let (third, ()) = tokio::join!(rig.starts.start(&click), answer);
    assert_eq!(third, Ok(StartAnswer::Sent));
    let stop = sent("stop", json!({"GAME_PORT": "25565"}));
    let all = json!({"GAME_PORT": "25565", "TOKEN": "hunter2"});
    assert_eq!(rig.posts(), [stop, sent("backup", all)]);
}
