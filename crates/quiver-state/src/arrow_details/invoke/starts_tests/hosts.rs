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
        .save(LOCAL_CONNECTION_ID, GAME, &token(), "hunter2")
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
