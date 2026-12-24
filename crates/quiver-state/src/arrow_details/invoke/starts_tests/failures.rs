use tokio::sync::oneshot;

use super::*;
use crate::arrow_details::tries::{FailedTry, Tried, TryFailure};

fn refuse(
    rig: &Rig,
    method: Method,
    path: &str,
) {
    rig.api
        .route_error(method, path, 422, "a service cannot start");
}

fn failed(tried: Tried) -> Option<FailedTry> {
    Some(FailedTry {
        arrow: GAME.into(),
        tried,
        failure: TryFailure::Refused("a service cannot start".into()),
    })
}

fn backup() -> StartRequest {
    StartRequest::new(LOCAL_CONNECTION_ID, GAME, Action::Run("backup".into()))
}

fn shown(rig: &Rig) -> Option<FailedTry> {
    rig.starts.tries().failed(LOCAL_CONNECTION_ID, GAME)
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
async fn an_uninstall_and_a_removal_core_refused_are_kept() {
    let rig = rig();
    refuse(&rig, Method::Post, &format!("{RUN}/uninstall"));
    refuse(&rig, Method::Delete, PATH);
    let (host, starts) = (LOCAL_CONNECTION_ID, &rig.starts);
    assert!(starts.uninstall(host, GAME).await.is_ok());
    assert_eq!(shown(&rig), failed(Tried::Uninstall));
    assert!(starts.remove_from_library(host, GAME).await.is_err());
    assert_eq!(shown(&rig), failed(Tried::RemoveFromLibrary));
}

#[tokio::test]
async fn an_arrow_leaves_the_library_of_its_host_only() {
    let rig = rig();
    rig.api.route_status(Method::Delete, PATH, 204, None);
    let removed = rig.starts.remove_from_library(LOCAL_CONNECTION_ID, GAME);
    assert_eq!(removed.await, Ok(()));
    let elsewhere = rig.starts.remove_from_library("another", GAME);
    assert_eq!(elsewhere.await, Err(Error::HostChanged));
    assert_eq!(rig.api.calls_to(Method::Delete, PATH), 1);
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
async fn what_core_already_runs_is_not_sent_again() {
    let rig = rig();
    let running = |method: &str| json!({"method": method, "variables": {}, "steps": []});
    rig.change_detail(|detail| detail["active_run"] = running("_execute"));
    assert_eq!(rig.ask(Action::Start).await, StartAnswer::UnderWay);
    rig.change_detail(|detail| detail["active_run"] = running("_uninstall"));
    let removal = rig.starts.uninstall(LOCAL_CONNECTION_ID, GAME).await;
    assert_eq!(removal, Ok(RemovalAnswer::StillGoing));
    assert_eq!(rig.posts(), []);
}
