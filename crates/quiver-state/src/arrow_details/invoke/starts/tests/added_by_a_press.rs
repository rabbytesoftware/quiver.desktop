use super::*;
use crate::queries::download_mutations::DOWNLOADS_PATH;

const INSTALL: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/install";

fn seen(is_in_the_library: bool) -> Value {
    let mut detail: Value = serde_json::from_str(ARROW_DETAIL).unwrap();
    detail["state"] = json!("absent");
    detail["user_installed"] = json!(is_in_the_library);
    for field in ["installed_at", "active_run", "last_return"] {
        detail[field] = Value::Null;
    }
    detail
}

fn rig_where_it_is(in_the_library: bool) -> Rig {
    let rig = rig();
    rig.api.route(Method::Get, PATH, seen(in_the_library));
    rig.api
        .answer_downloads(&json!({"paused": false, "jobs": []}));
    let api = rig.api.clone();
    rig.api.route_fn(Method::Post, PATH, move |_| {
        api.route(Method::Get, PATH, seen(true));
        async {
            Ok(ApiResult {
                status: 201,
                data: None,
            })
        }
    });
    rig.api.route_status(Method::Delete, PATH, 204, None);
    rig
}

fn changes(rig: &Rig) -> Vec<(Method, String)> {
    let calls = rig.api.calls().into_iter();
    calls
        .filter(|call| call.method != Method::Get)
        .map(|call| (call.method, call.path))
        .collect()
}

fn added() -> (Method, String) {
    (Method::Post, PATH.into())
}

fn asked_to_install() -> (Method, String) {
    (Method::Post, INSTALL.into())
}

fn taken_out() -> (Method, String) {
    (Method::Delete, PATH.into())
}

async fn install(rig: &Rig) -> Result<StartAnswer> {
    rig.starts.start(&request(Action::Install)).await
}

fn refusal() -> Result<StartAnswer> {
    Err(ApiError::new("a service cannot start", 422).into())
}

#[tokio::test]
async fn only_what_a_refused_press_added_leaves_the_library_again() {
    for (was_there, wanted) in [
        (false, vec![added(), asked_to_install(), taken_out()]),
        (true, vec![asked_to_install()]),
    ] {
        let rig = rig_where_it_is(was_there);
        refuse(&rig, Method::Post, INSTALL);
        assert_eq!(install(&rig).await, refusal());
        assert_eq!(changes(&rig), wanted);
    }
}

#[tokio::test]
async fn a_refused_install_is_the_answer_though_the_arrow_cannot_be_taken_out() {
    for (method, path) in [(Method::Delete, PATH), (Method::Get, DOWNLOADS_PATH)] {
        let rig = rig_where_it_is(false);
        refuse(&rig, Method::Post, INSTALL);
        rig.api.route_error(method, path, 500, "no room left");
        assert_eq!(install(&rig).await, refusal(), "{path}");
    }
}

#[tokio::test]
async fn an_arrow_stays_once_its_start_is_taken_or_when_it_was_only_added() {
    for (action, wanted) in [
        (Action::Install, vec![added(), asked_to_install()]),
        (Action::AddToLibrary, vec![added()]),
    ] {
        let rig = rig_where_it_is(false);
        let answer = rig.starts.start(&request(action)).await;
        assert_eq!(answer, Ok(StartAnswer::Sent));
        assert_eq!(changes(&rig), wanted);
    }
}
