use super::*;

const NIGHTLY: &str = "github.com/acme/game@nightly";

fn switch_to(selector: &str) -> StartRequest {
    let to = selector.to_owned();
    request(Action::Switch { to })
}

async fn noted_after(
    selector: &str,
    answer: std::result::Result<ApiResult<Option<serde_json::Value>>, ApiError>,
) -> (Option<String>, Option<String>) {
    let rig = rig();
    let saved = rig.saved.clone();
    let while_out = Arc::new(Mutex::new(None));
    let told = while_out.clone();
    let path = format!("{PATH}/switch");
    rig.api.route_fn(Method::Post, &path, move |_| {
        *told.lock().unwrap() = saved.switched_from(LOCAL_CONNECTION_ID, NIGHTLY);
        std::future::ready(answer.clone())
    });
    drop(rig.starts.start(&switch_to(selector)).await);
    let noted = rig.saved.switches(LOCAL_CONNECTION_ID).remove(GAME);
    let while_out = while_out.lock().unwrap().take();
    (while_out, noted)
}

#[tokio::test]
async fn a_switch_is_noted_before_it_is_sent_and_follows_the_name_core_gives() {
    let named = |row: &str| ApiResult {
        status: 202,
        data: Some(json!({ "namespace": row })),
    };
    let lost = ApiError::transport("connection reset");
    let refused = ApiError::new("it runs", 422);
    let renamed = ApiError {
        namespace: Some("github.com/acme/game@nightly-latest".into()),
        ..ApiError::new("a value is missing", 422)
    };
    let latest = "github.com/acme/game@nightly-latest";
    for (answer, expected) in [
        (Ok(named(NIGHTLY)), NIGHTLY),
        (Ok(named(latest)), latest),
        (Err(lost), NIGHTLY),
        (Err(refused), NIGHTLY),
        (Err(renamed), latest),
    ] {
        let noted = noted_after("nightly", answer.clone()).await;
        assert_eq!(
            noted,
            (Some(GAME.into()), Some(expected.into())),
            "{answer:?}"
        );
    }
}

#[tokio::test]
async fn trying_the_version_again_that_an_arrow_follows_already_is_no_switch_of_rows() {
    let answer = ApiResult {
        status: 202,
        data: None,
    };
    assert_eq!(noted_after("stable", Ok(answer)).await, (None, None));
}
