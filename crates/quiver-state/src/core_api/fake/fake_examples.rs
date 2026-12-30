use serde_json::Value;

use super::FakeCoreApi;
use crate::core_api::Method;

macro_rules! example {
    ($file:literal) => {
        include_str!(concat!("../../../tests/fixtures/contract/", $file))
    };
}

pub const ARROW_REMOVED: &str = example!("arrow_removed.json");
pub const ARROW_UPSERTED: &str = example!("arrow_upserted.json");
pub const RUNTIME_BESIDE_ENDED: &str = example!("runtime_beside_ended.json");
pub const RUNTIME_BESIDE_RUN: &str = example!("runtime_beside_run.json");
pub const RUNTIME_DOWNLOADING: &str = example!("runtime_downloading.json");

const GAME_DETAIL: &str = example!("arrow_detail.json");
const ACCEPTED_CHANGES: [&str; 3] = [
    "/v0/arrow/github.com%2Fchar2cs%2Fcrowbar%40stable/switch",
    "/v0/runtime/github.com%2Facme%2Fblender%40stable/install",
    "/v0/runtime/github.com%2Fchar2cs%2Fcrowbar%40stable/update",
];
const DOWNLOAD_OF_BLENDER: &str = "/v0/runtime/github.com%2Facme%2Fblender%40stable/download";
const OK: u16 = 200;
const NO_CONTENT: u16 = 204;
const ACCEPTED: u16 = 202;
const RUNTIMES_PATH: &str = "/v0/runtime";

const ANSWERS: &[(Method, &str, u16, &str)] = &[
    (Method::Get, "/v0/arrow", OK, example!("arrow_list.json")),
    (
        Method::Get,
        "/v0/arrow/github.com%2Facme%2Fgame%40stable",
        OK,
        GAME_DETAIL,
    ),
    (
        Method::Get,
        "/v0/arrow/github.com%2Fchar2cs%2Fcrowbar%40stable",
        OK,
        example!("arrow_detail_parent.json"),
    ),
    (
        Method::Get,
        "/v0/arrow/github.com%2Facme%2Fcrowbar-jira%40stable",
        OK,
        example!("arrow_detail_extension.json"),
    ),
    (
        Method::Get,
        "/v0/arrow/github.com%2Facme%2Fgame%40stable/usage",
        OK,
        example!("usage.json"),
    ),
    (
        Method::Get,
        "/v0/runtime/github.com%2Facme%2Fgame%40stable/output",
        OK,
        example!("output.json"),
    ),
    (
        Method::Get,
        "/v0/system/platform",
        OK,
        example!("platform.json"),
    ),
    (
        Method::Get,
        "/v0/search",
        OK,
        example!("search_results.json"),
    ),
    (Method::Get, "/v0/home", OK, example!("home.json")),
    (
        Method::Get,
        "/v0/collection/github.com%2Facme%2Fcollection",
        OK,
        example!("collection_detail.json"),
    ),
];

impl FakeCoreApi {
    pub fn with_examples() -> serde_json::Result<Self> {
        let fake = Self::new();
        for (method, path, status, body) in ANSWERS {
            let data = serde_json::from_str::<Value>(body)?;
            fake.route_status(*method, path, *status, Some(data));
        }
        let runtime: Value = serde_json::from_str(RUNTIME_DOWNLOADING)?;
        fake.route(Method::Get, RUNTIMES_PATH, Value::Array(vec![runtime]));
        for method in [Method::Patch, Method::Delete] {
            fake.route_status(method, DOWNLOAD_OF_BLENDER, NO_CONTENT, None);
        }
        for path in ACCEPTED_CHANGES {
            fake.route_status(Method::Post, path, ACCEPTED, None);
        }
        fake.answer_update(&serde_json::from_str(GAME_DETAIL)?);
        Ok(fake)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::core_api::{CoreApi, CoreApiExt, StreamEvent};
    use crate::namespace::encode_uri_component;

    fn arrow(namespace: &str) -> String {
        format!("/v0/arrow/{}", encode_uri_component(namespace))
    }

    fn runtime(
        namespace: &str,
        action: &str,
    ) -> String {
        format!("/v0/runtime/{}/{action}", encode_uri_component(namespace))
    }

    #[tokio::test]
    async fn every_read_answers_with_its_whole_example() {
        let api = FakeCoreApi::with_examples().unwrap();
        let game = arrow("github.com/acme/game@stable");
        let collection = encode_uri_component("github.com/acme/collection");
        for (path, example) in [
            (
                "/v0/arrow?user_installed=true".into(),
                example!("arrow_list.json"),
            ),
            (format!("{game}/usage"), example!("usage.json")),
            (game, example!("arrow_detail.json")),
            (
                arrow("github.com/char2cs/crowbar@stable"),
                example!("arrow_detail_parent.json"),
            ),
            (
                arrow("github.com/acme/crowbar-jira@stable"),
                example!("arrow_detail_extension.json"),
            ),
            (
                "/v0/search?q=jira&limit=100&os=linux%2Famd64".into(),
                example!("search_results.json"),
            ),
            ("/v0/system/platform".into(), example!("platform.json")),
            ("/v0/home".into(), example!("home.json")),
            (
                format!("/v0/collection/{collection}"),
                example!("collection_detail.json"),
            ),
        ] {
            let expected: Value = serde_json::from_str(example).unwrap();
            assert_eq!(api.get_json(&path).await.unwrap(), expected, "{path}");
        }
    }

    #[tokio::test]
    async fn what_a_method_printed_is_answered() {
        let api = FakeCoreApi::with_examples().unwrap();
        let path = runtime("github.com/acme/game@stable", "output?method=execute");
        assert_eq!(
            api.get_json(&path).await.unwrap(),
            json!({
                "method": "execute",
                "execution_id": "3f0c9a52-7d1e-4b86-9c1f-5a2be08d6e47",
                "text": "Listening on 8080\n",
                "next": 18,
                "reset": false,
                "running": true,
            })
        );
    }

    #[tokio::test]
    async fn install_update_and_switch_are_accepted() {
        let api = FakeCoreApi::with_examples().unwrap();
        let crowbar = "github.com/char2cs/crowbar@stable";
        for path in [
            runtime("github.com/acme/blender@stable", "install"),
            runtime(crowbar, "update"),
            format!("{}/switch", arrow(crowbar)),
        ] {
            let answer = api.request(Method::Post, &path, None).await.unwrap();
            assert_eq!((answer.status, answer.data), (ACCEPTED, None));
        }
    }

    #[tokio::test]
    async fn every_live_message_can_be_sent() {
        let api = FakeCoreApi::with_examples().unwrap();
        let arrows = [ARROW_UPSERTED, ARROW_REMOVED];
        let runs = [
            RUNTIME_DOWNLOADING,
            RUNTIME_BESIDE_RUN,
            RUNTIME_BESIDE_ENDED,
        ];
        assert_pushes(&api, "/v0/arrow", &arrows).await;
        assert_pushes(&api, "/v0/runtime", &runs).await;
    }

    async fn assert_pushes(
        api: &FakeCoreApi,
        path: &str,
        sent: &[&str],
    ) {
        let mut stream = api.open_stream(path).await.unwrap();
        let handle = api.wait_stream(path, 0).await;
        sent.iter().for_each(|text| handle.send_text(*text));
        for expected in sent {
            let message = StreamEvent::Message((*expected).into());
            assert_eq!(stream.next().await, message, "{path}");
        }
    }

    #[tokio::test]
    async fn a_route_without_an_example_answers_a_plain_404() {
        let api = FakeCoreApi::with_examples().unwrap();
        let err = api.get_json("/v0/unknown").await.unwrap_err();
        assert_eq!((err.status, err.code), (404, None));
    }
}
