use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::sync::oneshot;

use super::*;

async fn while_reading(
    rig: &Rig,
    happens: impl Fn() + Send + Sync + 'static,
) -> Result<StartAnswer> {
    rig.api.route_fn(Method::Get, PATH, move |_| {
        happens();
        async {
            Ok(ApiResult {
                status: 200,
                data: serde_json::from_str(ARROW_DETAIL).ok(),
            })
        }
    });
    rig.saved
        .start_saving(LOCAL_CONNECTION_ID, GAME)
        .save(&token(), "hunter2")
        .await
        .unwrap();
    let request = StartRequest::new(LOCAL_CONNECTION_ID, GAME, Action::Run("backup".into()));
    rig.starts.start(&request).await
}

#[tokio::test]
async fn a_switch_nobody_heard_of_yet_never_gives_the_new_host_the_old_ones_values() {
    let rig = rig();
    let api = rig.api.clone();
    let answer = while_reading(&rig, move || api.set_active_host("another")).await;
    assert_eq!(answer, Ok(StartAnswer::Sent));
    assert_eq!(rig.api.calls_on("another"), []);
    let body = values(json!({"TOKEN": "hunter2"}));
    assert_eq!(rig.posts(), [(format!("{RUN}/backup"), body)]);
}

#[tokio::test]
async fn a_start_in_the_middle_of_a_switch_sends_nothing() {
    let rig = rig();
    let host = rig.host.clone();
    let answer = while_reading(&rig, move || host.enter("another")).await;
    assert_eq!(answer, Err(Error::HostChanged));
    assert_eq!(rig.posts(), []);
}

#[tokio::test]
async fn an_answer_for_one_host_is_never_used_or_saved_for_another() {
    let rig = rig();
    let agreed = StartRequest {
        allowed: internet(&["GAME_PORT"]),
        ..StartRequest::new(LOCAL_CONNECTION_ID, GAME, Action::Start)
    };
    rig.host.enter("another");
    rig.api.set_active_host("another");
    assert_eq!(rig.starts.start(&agreed).await, Err(Error::HostChanged));
    rig.host.enter(LOCAL_CONNECTION_ID);
    assert_eq!(rig.starts.start(&agreed).await, Err(Error::HostChanged));
    assert_eq!(rig.api.calls(), []);
    for host in [LOCAL_CONNECTION_ID, "another"] {
        assert_eq!(rig.saved.allowed(host, GAME, "execute"), []);
    }
}

#[tokio::test]
async fn a_start_core_refused_is_kept_until_the_next_one_is_accepted() {
    let rig = rig();
    let path = format!("{RUN}/backup");
    refuse(&rig, Method::Post, &path);
    assert!(rig.starts.start(&backup()).await.is_err());
    let tried = Tried::Action(Action::Run("backup".into()));
    assert_eq!(shown(&rig), failed(tried));
    rig.api.route_status(Method::Post, &path, 202, None);
    let again = rig.starts.start(&backup()).await;
    assert_eq!(again, Ok(StartAnswer::Sent));
    assert_eq!(shown(&rig), None);
}

#[tokio::test]
async fn an_earlier_failure_stays_when_the_next_start_asks_or_is_not_sent() {
    let rig = rig();
    refuse(&rig, Method::Post, &format!("{RUN}/backup"));
    assert!(rig.starts.start(&backup()).await.is_err());
    let kept = failed(Tried::Action(Action::Run("backup".into())));
    let asked = rig.ask(Action::Start).await;
    assert!(matches!(asked, StartAnswer::AskConsent(_)));
    assert_eq!(shown(&rig), kept);
    let host = rig.host.clone();
    let answer = while_reading(&rig, move || host.enter("another")).await;
    assert_eq!(answer, Err(Error::HostChanged));
    assert_eq!(shown(&rig), kept);
}

#[tokio::test]
async fn a_start_that_cannot_reach_core_is_told_instead_of_the_earlier_failure() {
    let rig = rig();
    refuse(&rig, Method::Post, &format!("{RUN}/backup"));
    assert!(rig.starts.start(&backup()).await.is_err());
    let away = ApiError::new("no route to host", 0);
    let (seen, error) = (rig.starts.tries().clone(), away.clone());
    rig.api.route_fn(Method::Get, PATH, move |_| {
        assert!(seen.failed(LOCAL_CONNECTION_ID, GAME).is_some());
        let error = error.clone();
        async move { Err(error) }
    });
    let answer = rig.starts.start(&request(Action::Start)).await;
    assert_eq!(answer, Err(away.clone().into()));
    let told = FailedTry {
        failure: TryFailure::Refused(Error::from(away).to_string()),
        ..failed(Tried::Action(Action::Start)).unwrap()
    };
    assert_eq!(shown(&rig), Some(told));
}

async fn a_lost_answer_reads_the_library_once(
    action: Action,
    path: &str,
) {
    let rig = rig();
    if action == Action::AddToLibrary {
        rig.change_detail(|detail| detail["user_installed"] = json!(false));
    }
    let lost = ApiError::transport("connection reset");
    let error = lost.clone();
    rig.api.route_fn(Method::Post, path, move |_| {
        let error = error.clone();
        async move { Err(error) }
    });
    let reads = Arc::new(AtomicUsize::new(0));
    let counted = reads.clone();
    rig.arrows.set_catalog_refresh(move || {
        counted.fetch_add(1, Ordering::SeqCst);
    });
    let answer = rig.starts.start(&request(action)).await;
    assert_eq!(answer, Err(lost.into()));
    assert_eq!(rig.api.calls_to(Method::Post, path), 1);
    assert_eq!(reads.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_change_whose_answer_was_lost_reads_the_library_and_is_not_sent_again() {
    let to = "beta".to_owned();
    a_lost_answer_reads_the_library_once(Action::Switch { to }, &format!("{PATH}/switch")).await;
    a_lost_answer_reads_the_library_once(Action::AddToLibrary, PATH).await;
}

#[tokio::test]
async fn an_uninstall_and_a_removal_core_refused_are_kept() {
    let rig = rig();
    refuse(&rig, Method::Post, &format!("{RUN}/uninstall"));
    refuse(&rig, Method::Delete, PATH);
    let (host, starts) = (LOCAL_CONNECTION_ID, &rig.starts);
    assert!(starts.uninstall(host, GAME).await.is_ok());
    assert_eq!(shown(&rig), failed(Tried::Uninstall));
    rig.is_not_installed();
    assert!(starts.remove_from_library(host, GAME).await.is_err());
    assert_eq!(shown(&rig), failed(Tried::RemoveFromLibrary));
}

#[tokio::test]
async fn two_quick_clicks_send_one_request() {
    let rig = rig();
    let path = format!("{RUN}/backup");
    let (accept, accepted) = oneshot::channel::<()>();
    let waiting = Mutex::new(Some(accepted));
    rig.api.route_fn(Method::Post, &path, move |_| {
        let accepted = waiting.lock().unwrap().take();
        async move {
            accepted.unwrap().await.unwrap();
            Ok(ApiResult {
                status: 202,
                data: None,
            })
        }
    });
    let starts = rig.starts.clone();
    let first = tokio::spawn(async move { starts.start(&backup()).await });
    rig.api.wait_call(Method::Post, &path).await;
    let second = rig.starts.start(&backup()).await;
    assert_eq!(second, Ok(StartAnswer::UnderWay));
    accept.send(()).unwrap();
    assert_eq!(first.await.unwrap(), Ok(StartAnswer::Sent));
    assert_eq!(rig.api.calls_to(Method::Post, &path), 1);
}

#[tokio::test]
async fn an_uninstall_is_sent_once_and_says_how_it_went() {
    let rig = rig();
    let answer = rig
        .starts
        .uninstall(LOCAL_CONNECTION_ID, GAME)
        .await
        .unwrap();
    assert_eq!(answer, RemovalAnswer::Started);
    assert_eq!(
        rig.posts(),
        [(format!("{RUN}/uninstall"), values(json!({})))]
    );
}
