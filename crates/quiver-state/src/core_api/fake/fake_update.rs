use serde_json::{json, Value};

use super::FakeCoreApi;
use crate::core_api::{ApiResult, Method};

const GAME: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable";
const UPDATE: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/update";
const OK: u16 = 200;
const ACCEPTED: u16 = 202;

fn updated(detail: &Value) -> Value {
    let mut detail = detail.clone();
    detail["resolved_ref"] = detail["available"]["ref"].clone();
    detail["available"] = Value::Null;
    detail["outdated"] = json!(false);
    detail
}

impl FakeCoreApi {
    pub fn answer_update(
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
    async fn the_game_has_its_new_version_after_an_update() {
        let api = FakeCoreApi::with_examples().unwrap();
        let version = |detail: &Value| {
            let read = |key: &str| detail[key].clone();
            [read("resolved_ref"), read("outdated")]
        };
        let before = api.get_json(GAME).await.unwrap();
        assert_eq!(version(&before), [json!("v1.4.0"), json!(true)]);
        let accepted = api.request(Method::Post, UPDATE, None).await.unwrap();
        assert_eq!(accepted.status, ACCEPTED);
        let after = api.get_json(GAME).await.unwrap();
        assert_eq!(version(&after), [json!("v1.5.0"), json!(false)]);
    }
}
