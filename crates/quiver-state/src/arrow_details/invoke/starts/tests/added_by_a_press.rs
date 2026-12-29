use super::*;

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
    let rig = rig_where_it_is(false);
    refuse(&rig, Method::Post, INSTALL);
    rig.api
        .route_error(Method::Delete, PATH, 500, "no room left");
    assert_eq!(install(&rig).await, refusal());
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

#[tokio::test]
async fn an_arrow_stays_when_the_answer_to_its_install_is_lost() {
    let rig = rig_where_it_is(false);
    let lost = ApiError::unanswered("connection reset", 502);
    let answer = lost.clone();
    rig.api.route_fn(Method::Post, INSTALL, move |_| {
        std::future::ready(Err(answer.clone()))
    });
    assert_eq!(install(&rig).await, Err(lost.into()));
    assert_eq!(changes(&rig), [added(), asked_to_install()]);
}

async fn fill_in(rig: &Rig) {
    let port = variable("GAME_PORT", "number", false);
    rig.save(GAME, &port, "25570").await;
}

fn port_once_it_has_left(rig: &Rig) -> Option<String> {
    rig.saved.forget(LOCAL_CONNECTION_ID, GAME).unwrap();
    let mut saved = rig.saved.of(LOCAL_CONNECTION_ID, GAME);
    saved.values.remove("GAME_PORT")
}

#[tokio::test]
async fn values_filled_in_before_stay_when_the_arrow_is_taken_back() {
    let rig = rig_where_it_is(false);
    fill_in(&rig).await;
    refuse(&rig, Method::Post, INSTALL);
    assert_eq!(install(&rig).await, refusal());
    assert_eq!(port_once_it_has_left(&rig).as_deref(), Some("25570"));
}

#[tokio::test]
async fn values_go_with_an_arrow_that_could_not_be_taken_back_and_is_removed_later() {
    let rig = rig_where_it_is(false);
    fill_in(&rig).await;
    refuse(&rig, Method::Post, INSTALL);
    rig.api.route_error(Method::Delete, PATH, 500, "busy");
    assert_eq!(install(&rig).await, refusal());
    assert_eq!(port_once_it_has_left(&rig), None);
}

#[tokio::test]
async fn values_go_when_a_person_removes_the_arrow() {
    let rig = rig_where_it_is(true);
    fill_in(&rig).await;
    let starts = &rig.starts;
    let removed = starts.remove_from_library(LOCAL_CONNECTION_ID, GAME).await;
    assert_eq!((removed, changes(&rig)), (Ok(()), vec![taken_out()]));
    assert_eq!(port_once_it_has_left(&rig), None);
}
