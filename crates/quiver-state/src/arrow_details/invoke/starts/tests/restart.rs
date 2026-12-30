use futures_util::future::FutureExt;

use super::*;

fn answers_a_stop(
    rig: &Rig,
    state: ArrowState,
    then: impl Fn() + Send + Sync + 'static,
) {
    rig.in_library(ArrowState::Running);
    let arrows = rig.arrows.clone();
    rig.api
        .route_fn(Method::Post, &format!("{RUN}/stop"), move |_| {
            arrows.apply_runtime_update(RuntimeUpdate {
                namespace: GAME.into(),
                state,
                ..RuntimeUpdate::default()
            });
            then();
            async {
                Ok(ApiResult {
                    status: 202,
                    data: None,
                })
            }
        });
}

fn stops_when_asked(
    rig: &Rig,
    then: impl Fn() + Send + Sync + 'static,
) {
    answers_a_stop(rig, ArrowState::Ready, then);
}

fn stops_slowly(rig: &Rig) {
    answers_a_stop(rig, ArrowState::Stopping, || ());
}

async fn until_it_stops(rig: &Rig) {
    let mut changes = rig.arrows.store().subscribe();
    while rig.arrows.live_state(GAME) != Some(ArrowState::Stopping) {
        changes.changed().await.unwrap();
    }
}

#[tokio::test]
async fn a_restart_asks_before_it_stops_and_starts_once_stopped() {
    let rig = rig();
    rig.in_library(ArrowState::Running);
    assert_eq!(
        rig.ask(Action::Restart).await,
        question(
            Action::Restart,
            "GAME_PORT",
            PortProtocol::Udp,
            internet(&["GAME_PORT"]),
        )
    );
    assert_eq!(rig.posts(), []);

    let (arrows, api) = (rig.arrows.clone(), rig.api.clone());
    api.route_fn(Method::Post, &format!("{RUN}/stop"), move |_| {
        for state in [ArrowState::Stopping, ArrowState::Ready] {
            arrows.apply_runtime_update(RuntimeUpdate {
                namespace: GAME.into(),
                state,
                ..RuntimeUpdate::default()
            });
        }
        async {
            Ok(ApiResult {
                status: 202,
                data: None,
            })
        }
    });
    let agreed = rig.agree(Action::Restart, internet(&["GAME_PORT"])).await;
    assert_eq!(agreed, StartAnswer::Sent);
    let paths: Vec<String> = rig.posts().into_iter().map(|(path, _)| path).collect();
    assert_eq!(paths, [format!("{RUN}/stop"), format!("{RUN}/execute")]);
}

#[tokio::test]
async fn a_restart_starts_nothing_on_the_host_shown_once_it_has_stopped() {
    let rig = rig();
    rig.in_library(ArrowState::Running);
    let (arrows, api, host) = (rig.arrows.clone(), rig.api.clone(), rig.host.clone());
    let stop = format!("{RUN}/stop");
    rig.api.route_fn(Method::Post, &stop, move |_| {
        for state in [ArrowState::Stopping, ArrowState::Ready] {
            arrows.apply_runtime_update(RuntimeUpdate {
                namespace: GAME.into(),
                state,
                ..RuntimeUpdate::default()
            });
        }
        host.enter("another");
        api.set_active_host("another");
        async {
            Ok(ApiResult {
                status: 202,
                data: None,
            })
        }
    });
    let agreed = StartRequest {
        allowed: internet(&["GAME_PORT"]),
        ..StartRequest::new(LOCAL_CONNECTION_ID, GAME, Action::Restart)
    };
    assert_eq!(rig.starts.start(&agreed).await, Err(Error::HostChanged));
    let paths: Vec<String> = rig.posts().into_iter().map(|(path, _)| path).collect();
    assert_eq!(paths, [stop]);
    assert_eq!(rig.api.calls_on("another"), []);
}

#[tokio::test]
async fn a_restart_stops_at_once_and_starts_with_the_secret_when_it_comes() {
    let (rig, secrets) = filled_rig(ONLY_TO_RUN).await;
    let question = next_question(&secrets);
    stops_when_asked(&rig, move || question.answer.send(()).unwrap());
    let answer = rig.starts.start(&request(Action::Restart)).await;
    assert_eq!(answer, Ok(StartAnswer::Sent));
    assert_eq!(
        rig.posts(),
        [
            sent("stop", json!({"GAME_PORT": "25565"})),
            sent("execute", json!({"GAME_PORT": "25565", "TOKEN": "hunter2"})),
        ]
    );
}

#[tokio::test]
async fn a_restart_never_starts_with_a_value_that_became_invalid_meanwhile() {
    let (rig, secrets) = filled_rig(ONLY_TO_RUN).await;
    let question = next_question(&secrets);
    let saved = rig.saved.clone();
    stops_when_asked(&rig, move || {
        let loose = variable("GAME_PORT", "string", false);
        let saving = saved.start_saving(LOCAL_CONNECTION_ID, GAME);
        let save = saving.save(&loose, "70000");
        save.now_or_never().unwrap().unwrap();
        question.answer.send(()).unwrap();
    });
    let answer = rig.starts.start(&request(Action::Restart)).await;
    let invalid = vec![("GAME_PORT".into(), FieldError::AboveMax(65535.0))];
    assert_eq!(answer, Ok(StartAnswer::FixValues(invalid)));
    let stop = sent("stop", json!({"GAME_PORT": "25565"}));
    assert_eq!(rig.posts(), [stop]);
}

#[tokio::test]
async fn a_restart_whose_secret_does_not_come_only_stops() {
    let (rig, secrets) = filled_rig(NOT_AT_ALL).await;
    let question = next_question(&secrets);
    stops_when_asked(&rig, || ());
    let silent = Error::KeychainSilent {
        namespace: GAME.into(),
    };
    let answer = rig.starts.start(&request(Action::Restart)).await;
    assert_eq!(answer, Err(silent));
    let stop = sent("stop", json!({"GAME_PORT": "25565"}));
    assert_eq!(rig.posts(), [stop]);
    question.answer.send(()).unwrap();
}

#[tokio::test]
async fn a_stop_during_a_restart_leaves_the_arrow_stopped() {
    let rig = rig();
    let starts = rig.starts.clone();
    stops_when_asked(&rig, move || {
        let stop = StartRequest::new(LOCAL_CONNECTION_ID, GAME, Action::Stop);
        let answer = starts.start(&stop).now_or_never();
        assert_eq!(answer, Some(Ok(StartAnswer::UpToDate)));
    });
    let answer = rig.starts.start(&request(Action::Restart)).await;
    let replaced = Error::Replaced {
        namespace: GAME.into(),
    };
    assert_eq!(answer, Err(replaced));
    let stops: Vec<String> = rig.posts().into_iter().map(|(path, _)| path).collect();
    assert_eq!(stops, [format!("{RUN}/stop")]);
}

#[tokio::test(start_paused = true)]
async fn a_slow_stop_leaves_time_to_read_the_secret_that_came_meanwhile() {
    let limits = KeychainLimits::default();
    let (rig, secrets) = filled_rig(limits).await;
    let question = next_question(&secrets);
    stops_slowly(&rig);
    let click = request(Action::Restart);
    let slowly = async {
        question.is_open.await.unwrap();
        tokio::time::advance(limits.to_end).await;
        until_it_stops(&rig).await;
        tokio::time::advance(limits.to_run).await;
        question.answer.send(()).unwrap();
        rig.becomes(ArrowState::Ready);
    };
    let (answer, ()) = tokio::join!(rig.starts.start(&click), slowly);
    assert_eq!(answer, Ok(StartAnswer::Sent));
    let all = json!({"GAME_PORT": "25565", "TOKEN": "hunter2"});
    assert_eq!(rig.posts().last(), Some(&sent("execute", all)));
}

#[tokio::test]
async fn a_stop_or_an_uninstall_during_a_restart_ends_it() {
    for (action, method) in [(Some(Action::Stop), "stop"), (None, "uninstall")] {
        let (rig, _) = filled_rig(KeychainLimits::default()).await;
        stops_slowly(&rig);
        let click = request(Action::Restart);
        let then = async {
            until_it_stops(&rig).await;
            click_end(&rig, action).await;
            rig.becomes(ArrowState::Ready);
        };
        let (answer, ()) = tokio::join!(rig.starts.start(&click), then);
        let replaced = Error::Replaced {
            namespace: GAME.into(),
        };
        assert_eq!(answer, Err(replaced));
        let all = || json!({"GAME_PORT": "25565", "TOKEN": "hunter2"});
        assert_eq!(rig.posts(), [sent("stop", all()), sent(method, all())]);
    }
}

#[tokio::test]
async fn another_method_during_a_restart_does_not_keep_it_from_starting() {
    let (rig, _) = filled_rig(KeychainLimits::default()).await;
    stops_slowly(&rig);
    let click = request(Action::Restart);
    let then = async {
        until_it_stops(&rig).await;
        rig.starts.start(&backup()).await.unwrap();
        rig.becomes(ArrowState::Ready);
    };
    let (answer, ()) = tokio::join!(rig.starts.start(&click), then);
    assert_eq!(answer, Ok(StartAnswer::Sent));
    let methods = ["stop", "backup", "execute"].map(|method| format!("{RUN}/{method}"));
    let paths: Vec<String> = rig.posts().into_iter().map(|(path, _)| path).collect();
    assert_eq!(paths, methods);
}

#[tokio::test]
async fn a_restart_clicked_again_after_a_stop_still_starts() {
    let (rig, _) = filled_rig(KeychainLimits::default()).await;
    stops_slowly(&rig);
    let click = request(Action::Restart);
    let then = async {
        until_it_stops(&rig).await;
        rig.ask(Action::Stop).await;
        let again = rig.starts.start(&click);
        let ready = async { rig.becomes(ArrowState::Ready) };
        tokio::join!(again, ready).0
    };
    let answers = tokio::join!(rig.starts.start(&click), then);
    let both = (Ok(StartAnswer::Sent), Ok(StartAnswer::UnderWay));
    assert_eq!(answers, both);
    let methods = ["stop", "stop", "execute"].map(|method| format!("{RUN}/{method}"));
    let paths: Vec<String> = rig.posts().into_iter().map(|(path, _)| path).collect();
    assert_eq!(paths, methods);
}
