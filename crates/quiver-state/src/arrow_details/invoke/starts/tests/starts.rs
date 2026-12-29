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
async fn what_goes_on_without_an_answer_counts_as_sent() {
    let to = "beta".to_owned();
    for (action, path, is_sent) in [
        (Action::Install, format!("{RUN}/install"), true),
        (Action::Switch { to }, format!("{PATH}/switch"), true),
        (Action::Start, format!("{RUN}/execute"), false),
    ] {
        for (error, goes_on) in [
            (ApiError::unanswered("no answer", 504), is_sent),
            (ApiError::new("a gateway says so", 504), false),
            (ApiError::transport("connection refused"), false),
        ] {
            let rig = rig();
            let refusal = error.clone();
            rig.api.route_fn(Method::Post, &path, move |_| {
                std::future::ready(Err(refusal.clone()))
            });
            let answer = rig.starts.start(&request(action.clone())).await;
            let expected = match goes_on {
                true => Ok(StartAnswer::Sent),
                false => Err(error.into()),
            };
            assert_eq!(answer, expected, "{action:?}");
        }
    }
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

#[tokio::test]
async fn a_start_that_another_one_replaced_is_no_refusal() {
    let rig = rig();
    let path = format!("{RUN}/execute");
    let (refuse, refused) = oneshot::channel::<()>();
    let waiting = Mutex::new(Some(refused));
    rig.api.route_fn(Method::Post, &path, move |_| {
        let refused = waiting.lock().unwrap().take();
        async move {
            let Some(refused) = refused else {
                return Ok(ApiResult {
                    status: 202,
                    data: None,
                });
            };
            refused.await.unwrap();
            Err(ApiError::new("a service cannot start", 422))
        }
    });
    let starts = rig.starts.clone();
    let first = tokio::spawn(async move { starts.start(&request(Action::Start)).await });
    rig.api.wait_call(Method::Post, &path).await;
    for action in [Action::Stop, Action::Start] {
        let later = rig.starts.start(&request(action)).await;
        assert_eq!(later, Ok(StartAnswer::Sent));
    }
    refuse.send(()).unwrap();
    let replaced = Error::Replaced {
        namespace: GAME.into(),
    };
    assert_eq!(first.await.unwrap(), Err(replaced));
}
