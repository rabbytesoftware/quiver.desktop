use serde_json::{json, Value};

use super::FakeCoreApi;
use crate::core_api::{ApiResult, Method};

const GAME: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable";
const UPDATE: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/update";
const NEW_PORT: &str = "QUERY_PORT";
const EXECUTE: &str = "execute";
const OK: u16 = 200;
const ACCEPTED: u16 = 202;

fn ask_for_one_more_port(method: &mut Value) {
    let Some(ports) = method["consent"]["permissions"][0]["ports"].as_array_mut() else {
        return;
    };
    ports.push(json!(NEW_PORT));
}

fn updated(detail: &Value) -> Value {
    let mut detail = detail.clone();
    detail["resolved_ref"] = detail["available"]["ref"].clone();
    detail["available"] = Value::Null;
    detail["outdated"] = json!(false);
    detail["methods"]
        .as_array_mut()
        .into_iter()
        .flatten()
        .filter(|method| method["name"] == EXECUTE)
        .for_each(ask_for_one_more_port);
    detail
}

impl FakeCoreApi {
    pub fn answer_update_with_new_port(
        &self,
        detail: &Value,
        accepted: Value,
    ) {
        let (fake, updated) = (self.clone(), updated(detail));
        self.route_fn(Method::Post, UPDATE, move |_| {
            fake.route_status(Method::Get, GAME, OK, Some(updated.clone()));
            let accepted = accepted.clone();
            async move {
                Ok(ApiResult {
                    status: ACCEPTED,
                    data: Some(accepted),
                })
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core_api::{CoreApi, CoreApiExt};

    #[tokio::test]
    async fn the_new_version_of_the_game_uses_one_more_port() {
        let api = FakeCoreApi::with_examples().unwrap();
        let ports = "/methods/1/consent/permissions/0/ports";
        let before = api.get_json(GAME).await.unwrap();
        assert_eq!(before.pointer(ports), Some(&json!(["GAME_PORT"])));
        let accepted = api.request(Method::Post, UPDATE, None).await.unwrap();
        assert_eq!(accepted.status, ACCEPTED);
        let after = api.get_json(GAME).await.unwrap();
        assert_eq!(
            after.pointer(ports),
            Some(&json!(["GAME_PORT", "QUERY_PORT"]))
        );
        assert_eq!(
            (&after["resolved_ref"], &after["outdated"]),
            (&json!("v1.5.0"), &json!(false))
        );
    }
}
