mod fake_release;
mod hosts;
mod own_release;
mod rig;
mod secrets;

use std::sync::Mutex;

use serde_json::{json, Value};

use self::fake_release::FakeRelease;
use self::rig::{rig, rig_with, Rig};
use super::*;
use crate::arrow_details::banner::Action;
use crate::arrow_details::invoke::PlatformCheck;
use crate::arrow_details::release_variables::{
    release_variables, ReleaseFailure, ReleaseResolveErrorKind, QUIVER_DESKTOP_NAMESPACE,
};
use crate::arrow_details::variable_form::FieldError;
use crate::consent::{ConsentGroup, ConsentPort, ConsentQuestion};
use crate::core_api::{ApiError, ApiResult, FakeCoreApi, Method};
use crate::domain::{
    local_connection, ArrowState, ArrowVariable, ConsentPermission, PortProtocol, RuntimeUpdate,
    LOCAL_CONNECTION_ID,
};
use crate::persistence::ArrowCatalogRecord;
use crate::saved_settings::{in_memory_settings, MemorySecrets, MemorySettingsFile, SecretName};

const PLATFORM: &str = "/v0/system/platform";
const ARROW_DETAIL: &str = include_str!("../../../../tests/fixtures/contract/arrow_detail.json");
const GAME: &str = "github.com/acme/game@stable";
const PATH: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable";
const RUN: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable";

fn manifest() -> Value {
    json!({
        "namespace": "github.com/acme/game", "name": "Game", "tags": null,
        "variables": [
            {"name": "GAME_PORT", "description": "", "type": "number", "max": 65535},
            {"name": "TOKEN", "description": "", "type": "string", "sensitive": true}
        ],
        "targets": {},
        "manifest": {"netbridge": [
            {"name": "GAME_PORT", "protocol": "udp", "default": 1, "required": true},
            {"name": "QUERY_PORT", "protocol": "tcp", "default": 2, "required": true}
        ]}
    })
}

fn token() -> ArrowVariable {
    variable("TOKEN", "string", true)
}

fn internet(ports: &[&str]) -> Vec<ConsentPermission> {
    vec![ConsentPermission {
        kind: "internet".into(),
        arrow: GAME.into(),
        ports: ports.iter().map(|port| (*port).to_string()).collect(),
    }]
}

fn question(
    action: Action,
    port: &str,
    protocol: PortProtocol,
    permissions: Vec<ConsentPermission>,
) -> StartAnswer {
    StartAnswer::AskConsent(ConsentQuestion {
        arrow: "Game".into(),
        action,
        groups: vec![ConsentGroup {
            kind: "internet".into(),
            service: None,
            ports: vec![ConsentPort {
                name: port.into(),
                protocol: Some(protocol),
            }],
        }],
        permissions,
    })
}

fn values(pairs: Value) -> Option<Value> {
    Some(json!({ "variables": pairs }))
}

#[tokio::test]
async fn a_start_that_opens_a_port_asks_before_anything_is_sent() {
    let rig = rig();
    let asked = question(
        Action::Start,
        "GAME_PORT",
        PortProtocol::Udp,
        internet(&["GAME_PORT"]),
    );
    assert_eq!(rig.ask(Action::Start).await, asked);
    assert_eq!(rig.ask(Action::Start).await, asked);
    assert_eq!(rig.posts(), []);
}

#[tokio::test]
async fn a_yes_is_remembered_and_only_a_new_port_asks_again() {
    let rig = rig();
    let agreed = rig.agree(Action::Start, internet(&["GAME_PORT"])).await;
    assert_eq!(agreed, StartAnswer::Sent);
    assert_eq!(rig.ask(Action::Start).await, StartAnswer::Sent);
    assert_eq!(rig.ask(Action::Update).await, StartAnswer::Sent);
    assert_eq!(
        rig.ask(Action::Start).await,
        question(
            Action::Start,
            "QUERY_PORT",
            PortProtocol::Tcp,
            internet(&["GAME_PORT", "QUERY_PORT"]),
        )
    );
}

#[tokio::test]
async fn an_answer_about_one_port_does_not_cover_another_that_came_since() {
    let rig = rig();
    assert_eq!(rig.ask(Action::Update).await, StartAnswer::Sent);
    assert_eq!(
        rig.agree(Action::Start, internet(&["GAME_PORT"])).await,
        question(
            Action::Start,
            "QUERY_PORT",
            PortProtocol::Tcp,
            internet(&["GAME_PORT", "QUERY_PORT"]),
        )
    );
}

#[tokio::test]
async fn a_method_without_consent_and_an_older_host_ask_nothing() {
    let rig = rig();
    assert_eq!(
        rig.ask(Action::Run("backup".into())).await,
        StartAnswer::Sent
    );
    rig.change_detail(|detail| {
        detail.as_object_mut().unwrap().remove("methods");
    });
    assert_eq!(rig.ask(Action::Start).await, StartAnswer::Sent);
}

#[tokio::test]
async fn a_restart_asks_before_it_stops_and_starts_once_stopped() {
    let rig = rig();
    rig.in_library(ArrowState::Running);
    assert_eq!(
        rig.ask(Action::Restart).await,
        question(
            Action::Restart,
            "GAME_PORT",
            PortProtocol::Udp,
            internet(&["GAME_PORT"]),
        )
    );
    assert_eq!(rig.posts(), []);

    let (arrows, api) = (rig.arrows.clone(), rig.api.clone());
    api.route_fn(Method::Post, &format!("{RUN}/stop"), move |_| {
        for state in [ArrowState::Stopping, ArrowState::Ready] {
            arrows.apply_runtime_update(RuntimeUpdate {
                namespace: GAME.into(),
                state,
                ..RuntimeUpdate::default()
            });
        }
        async {
            Ok(ApiResult {
                status: 202,
                data: None,
            })
        }
    });
    let agreed = rig.agree(Action::Restart, internet(&["GAME_PORT"])).await;
    assert_eq!(agreed, StartAnswer::Sent);
    let paths: Vec<String> = rig.posts().into_iter().map(|(path, _)| path).collect();
    assert_eq!(paths, [format!("{RUN}/stop"), format!("{RUN}/execute")]);
}

fn variable(
    name: &str,
    var_type: &str,
    sensitive: bool,
) -> ArrowVariable {
    serde_json::from_value(json!({
        "name": name, "description": "", "type": var_type, "sensitive": sensitive
    }))
    .unwrap()
}

#[tokio::test]
async fn a_run_carries_the_saved_values() {
    let rig = rig();
    let save = |variable: &ArrowVariable, value: &str| {
        rig.saved
            .save(LOCAL_CONNECTION_ID, GAME, variable, value)
            .unwrap();
    };
    save(&variable("GAME_PORT", "number", false), "25565");
    save(&token(), "hunter2");
    rig.ask(Action::Run("backup".into())).await;
    assert_eq!(
        rig.posts(),
        [(
            format!("{RUN}/backup"),
            values(json!({"GAME_PORT": "25565", "TOKEN": "hunter2"}))
        )]
    );
}

#[tokio::test]
async fn a_run_right_after_a_switch_carries_the_values_that_are_still_moving() {
    let rig = rig();
    rig.saved
        .save(LOCAL_CONNECTION_ID, "game@old", &token(), "hunter2")
        .unwrap();
    drop(
        rig.saved
            .in_order(|saved| saved.move_to(LOCAL_CONNECTION_ID, "game@old", GAME)),
    );
    rig.ask(Action::Run("backup".into())).await;
    let sent = values(json!({"TOKEN": "hunter2"}));
    assert_eq!(rig.posts(), [(format!("{RUN}/backup"), sent)]);
}

#[tokio::test]
async fn a_saved_value_the_new_version_refuses_is_shown_and_never_holds_a_stop() {
    let rig = rig();
    let loose = variable("GAME_PORT", "string", false);
    rig.saved
        .save(LOCAL_CONNECTION_ID, GAME, &loose, "70000")
        .unwrap();
    assert_eq!(
        rig.ask(Action::Run("backup".into())).await,
        StartAnswer::FixValues(vec![("GAME_PORT".into(), FieldError::AboveMax(65535.0))])
    );
    assert_eq!(rig.ask(Action::Stop).await, StartAnswer::Sent);
}

#[tokio::test]
async fn an_arrow_from_outside_the_library_is_added_before_it_is_installed() {
    let rig = rig();
    rig.change_detail(|detail| detail["user_installed"] = json!(false));
    assert_eq!(rig.ask(Action::Install).await, StartAnswer::Sent);
    let paths: Vec<String> = rig.posts().into_iter().map(|(path, _)| path).collect();
    assert_eq!(paths, [PATH.to_string(), format!("{RUN}/install")]);
}

#[tokio::test]
async fn an_arrow_without_a_build_for_the_host_asks_before_it_is_added() {
    let rig = rig();
    rig.change_detail(|detail| detail["user_installed"] = json!(false));
    rig.host
        .read_platform(&local_connection(), "plan9/mips")
        .await;
    let platform = rig.host.platform().unwrap();
    assert_eq!(
        rig.ask(Action::AddToLibrary).await,
        StartAnswer::OtherPlatform(platform)
    );
    let anyway = StartRequest {
        platform_check: PlatformCheck::Accepted,
        ..StartRequest::new(LOCAL_CONNECTION_ID, GAME, Action::AddToLibrary)
    };
    assert_eq!(rig.starts.start(&anyway).await.unwrap(), StartAnswer::Sent);
}

#[tokio::test]
async fn an_extension_without_its_app_leads_to_the_app() {
    let rig = rig();
    rig.change_detail(|detail| {
        detail["extends"] = json!("github.com/char2cs/crowbar");
        detail["extension_type"] = json!("theme");
    });
    let parent = StartAnswer::OpenParent("github.com/char2cs/crowbar".into());
    assert_eq!(rig.ask(Action::Install).await, parent);
    assert_eq!(rig.posts(), []);

    rig.api
        .route_fn(Method::Post, &format!("{RUN}/backup"), |_| async {
            Err(ApiError {
                code: Some("extension_parent_missing".into()),
                ..ApiError::new("its app is not installed", 422)
            })
        });
    assert_eq!(rig.ask(Action::Run("backup".into())).await, parent);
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
