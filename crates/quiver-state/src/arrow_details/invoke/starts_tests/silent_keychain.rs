use std::pin::pin;
use std::sync::mpsc;
use std::time::Duration;

use futures_util::future::FutureExt;
use tokio::sync::oneshot;

use self::rig::rig_with_limits;
use super::*;
use crate::extensions::RemovalAnswer;

const OTHER: &str = "github.com/acme/other@stable";
const LONG: Duration = Duration::from_secs(3600);

const NOT_AT_ALL: KeychainLimits = KeychainLimits {
    to_end: Duration::ZERO,
    to_run: Duration::ZERO,
};

const ONLY_TO_RUN: KeychainLimits = KeychainLimits {
    to_end: Duration::ZERO,
    to_run: LONG,
};

struct Question {
    is_open: oneshot::Receiver<()>,
    answer: mpsc::Sender<()>,
}

fn next_question(secrets: &MemorySecrets) -> Question {
    let (open, is_open) = oneshot::channel();
    let (answer, answered) = mpsc::channel();
    secrets.before_next_use(move || {
        open.send(()).unwrap();
        answered.recv().ok();
    });
    Question { is_open, answer }
}

fn silent_rig(limits: KeychainLimits) -> (Rig, MemorySecrets) {
    let secrets = MemorySecrets::default();
    let file = Arc::new(MemorySettingsFile::default());
    let saved = SavedSettings::new(file, Arc::new(secrets.clone()));
    (rig_with_limits(saved, limits), secrets)
}

async fn filled_rig(limits: KeychainLimits) -> (Rig, MemorySecrets) {
    let (rig, secrets) = silent_rig(limits);
    let port = variable("GAME_PORT", "number", false);
    rig.save(GAME, &port, "25565").await;
    rig.save(GAME, &token(), "hunter2").await;
    (rig, secrets)
}

fn request(action: Action) -> StartRequest {
    StartRequest {
        allowed: internet(&["GAME_PORT"]),
        ..StartRequest::new(LOCAL_CONNECTION_ID, GAME, action)
    }
}

fn backup() -> StartRequest {
    request(Action::Run("backup".into()))
}

fn sent(
    method: &str,
    pairs: Value,
) -> (String, Option<Value>) {
    (format!("{RUN}/{method}"), values(pairs))
}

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

async fn click_end(
    rig: &Rig,
    action: Option<Action>,
) {
    match action {
        Some(action) => drop(rig.ask(action).await),
        None => uninstall(rig).await,
    }
}

async fn uninstall(rig: &Rig) {
    rig.starts
        .uninstall(LOCAL_CONNECTION_ID, GAME)
        .await
        .unwrap();
}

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
        let save = saved.save(LOCAL_CONNECTION_ID, GAME, &loose, "70000");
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
