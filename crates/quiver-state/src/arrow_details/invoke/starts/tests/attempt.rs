use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

#[tokio::test]
async fn an_arrow_from_outside_the_library_is_added_before_it_is_installed() {
    let rig = rig();
    rig.change_detail(|detail| detail["user_installed"] = json!(false));
    assert_eq!(rig.ask(Action::Install).await, StartAnswer::Sent);
    let paths: Vec<String> = rig.posts().into_iter().map(|(path, _)| path).collect();
    assert_eq!(paths, [PATH.to_string(), format!("{RUN}/install")]);
}

#[tokio::test]
async fn a_saved_value_the_new_version_refuses_is_shown_and_never_holds_a_stop() {
    let rig = rig();
    let loose = variable("GAME_PORT", "string", false);
    rig.saved
        .start_saving(LOCAL_CONNECTION_ID, GAME)
        .save(&loose, "70000")
        .await
        .unwrap();
    assert_eq!(
        rig.ask(Action::Run("backup".into())).await,
        StartAnswer::FixValues(vec![("GAME_PORT".into(), FieldError::AboveMax(65535.0))])
    );
    assert_eq!(rig.ask(Action::Stop).await, StartAnswer::Sent);
}

#[tokio::test]
async fn a_start_without_an_app_reads_the_library_again_and_is_kept() {
    const MESSAGE: &str = "this arrow has no app to start";
    let request = StartRequest {
        allowed: internet(&["GAME_PORT"]),
        ..StartRequest::new(LOCAL_CONNECTION_ID, GAME, Action::Start)
    };
    for (code, reads) in [("no_app", 1), ("service_failed", 0)] {
        let rig = rig();
        let read = Arc::new(AtomicUsize::new(0));
        let counter = read.clone();
        rig.arrows.set_catalog_refresh(move || {
            counter.fetch_add(1, Ordering::SeqCst);
        });
        rig.api.route_fn(
            Method::Post,
            &format!("{RUN}/execute"),
            move |_| async move {
                Err(ApiError {
                    code: Some(code.into()),
                    ..ApiError::new(MESSAGE, 422)
                })
            },
        );
        assert!(rig.starts.start(&request).await.is_err());
        assert_eq!(read.load(Ordering::SeqCst), reads, "{code}");
        let expected = FailedTry {
            shown_on: GAME.into(),
            acts_on: GAME.into(),
            tried: Tried::Action(Action::Start),
            failure: TryFailure::Refused(MESSAGE.into()),
        };
        assert_eq!(shown(&rig), Some(expected), "{code}");
    }
}

#[tokio::test]
async fn what_core_already_runs_is_not_sent_again() {
    let rig = rig();
    let running = |method: &str| json!({"method": method, "variables": {}, "steps": []});
    rig.change_detail(|detail| detail["active_run"] = running("_execute"));
    assert_eq!(rig.ask(Action::Start).await, StartAnswer::UnderWay);
    rig.change_detail(|detail| detail["active_run"] = running("_uninstall"));
    let removal = rig.starts.uninstall(LOCAL_CONNECTION_ID, GAME).await;
    assert_eq!(removal, Ok(RemovalAnswer::UnderWay));
    assert_eq!(rig.posts(), []);
}
