mod added_by_a_press;
mod attempt;
mod checks;
mod fake_release;
mod installing;
mod leaving;
mod question;
mod release;
mod restart;
mod rig;
mod run_values;
mod silent_keychain;
mod starts;
mod switching;

use std::sync::Mutex;

use serde_json::{json, Value};

use self::fake_release::FakeRelease;
use self::question::next_question;
use self::rig::{rig, rig_with, rig_with_limits, Rig};
use self::silent_keychain::{filled_rig, silent_rig, NOT_AT_ALL, ONLY_TO_RUN};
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
const ARROW_DETAIL: &str = include_str!("../../../../../tests/fixtures/contract/arrow_detail.json");
const GAME: &str = "github.com/acme/game@stable";
const PATH: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable";
const RUN: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable";

fn step(command: &str) -> Value {
    json!({
        "type": "run", "title": "", "command": command, "elevated": false, "timeout": ""
    })
}

fn manifest() -> Value {
    manifest_starting_with("serve ${GAME_PORT}")
}

fn manifest_starting_with(command: &str) -> Value {
    json!({
        "namespace": "github.com/acme/game", "name": "Game", "tags": null,
        "variables": [
            {"name": "GAME_PORT", "description": "", "type": "number", "max": 65535},
            {"name": "TOKEN", "description": "", "type": "string", "sensitive": true}
        ],
        "targets": {"linux/amd64": {
            "requirements": {"cpu_cores": 1, "memory_gb": 1, "disk_gb": 1},
            "lifecycle": {
                "install": [], "update": [step("swap")],
                "execute": [step(command)], "stop": [], "uninstall": []
            },
            "methods": {"backup": {
                "name": "backup", "description": "", "available_in": ["running"],
                "steps": [step("copy")]
            }}
        }},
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

fn request(action: Action) -> StartRequest {
    StartRequest {
        allowed: internet(&["GAME_PORT"]),
        ..StartRequest::new(LOCAL_CONNECTION_ID, GAME, action)
    }
}

fn backup() -> StartRequest {
    request(Action::Run("backup".into()))
}

fn sent(
    method: &str,
    pairs: Value,
) -> (String, Option<Value>) {
    (format!("{RUN}/{method}"), values(pairs))
}

async fn uninstall(rig: &Rig) {
    rig.starts
        .uninstall(LOCAL_CONNECTION_ID, GAME)
        .await
        .unwrap();
}

async fn click_end(
    rig: &Rig,
    action: Option<Action>,
) {
    match action {
        Some(action) => drop(rig.ask(action).await),
        None => uninstall(rig).await,
    }
}

fn refuse(
    rig: &Rig,
    method: Method,
    path: &str,
) {
    rig.api
        .route_error(method, path, 422, "a service cannot start");
}
