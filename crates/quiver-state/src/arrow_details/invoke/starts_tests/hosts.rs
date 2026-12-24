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
