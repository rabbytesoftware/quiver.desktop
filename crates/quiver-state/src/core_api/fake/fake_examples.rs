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
pub const DOWNLOAD_PROGRESS: &str = example!("download_progress.json");
pub const DOWNLOAD_PROGRESS_UNKNOWN_SIZE: &str = example!("download_progress_unknown_size.json");
pub const DOWNLOAD_QUEUE: &str = example!("download_queue.json");
pub const DOWNLOAD_QUEUE_EMPTY: &str = example!("download_queue_empty.json");
pub const RUNTIME_LAST_SIDE_RETURN: &str = example!("runtime_last_side_return.json");
pub const RUNTIME_SIDE_RUN: &str = example!("runtime_side_run.json");

const ACCEPTED_JOB: &str = example!("accepted_job.json");
const DOWNLOAD_LIST: &str = example!("download_list.json");
const GAME_DETAIL: &str = example!("arrow_detail.json");
const OK: u16 = 200;
const ACCEPTED: u16 = 202;
const DOWNLOAD_PATH: &str = "/v0/download";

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
        Method::Post,
        "/v0/arrow/github.com%2Fchar2cs%2Fcrowbar%40stable/switch",
        ACCEPTED,
        ACCEPTED_JOB,
    ),
    (
        Method::Post,
        "/v0/runtime/github.com%2Facme%2Fblender%40stable/install",
        ACCEPTED,
        ACCEPTED_JOB,
    ),
    (
        Method::Post,
        "/v0/runtime/github.com%2Fchar2cs%2Fcrowbar%40stable/update",
        ACCEPTED,
        ACCEPTED_JOB,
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
        fake.answer_downloads(&serde_json::from_str(DOWNLOAD_LIST)?);
        fake.answer_update_with_new_port(
            &serde_json::from_str(GAME_DETAIL)?,
            serde_json::from_str(ACCEPTED_JOB)?,
        );
        fake.send_on_open(DOWNLOAD_PATH, DOWNLOAD_QUEUE);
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
            (DOWNLOAD_PATH.to_string(), example!("download_list.json")),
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
        let path = runtime(
            "github.com/acme/game@stable",
            "output?method=install&tail=200",
        );
        assert_eq!(
            api.get_json(&path).await.unwrap(),
            json!({
                "method": "install",
                "execution_id": "41aa6d0e-58c3-4b92-a7f1-0c9e2d84b635",
                "text": "Unpacking files\nDone\n",
                "truncated": true,
                "running": false,
            })
        );
    }

    #[tokio::test]
    async fn install_update_and_switch_are_accepted_with_a_job() {
        let api = FakeCoreApi::with_examples().unwrap();
        let crowbar = "github.com/char2cs/crowbar@stable";
        for path in [
            runtime("github.com/acme/blender@stable", "install"),
            runtime(crowbar, "update"),
            format!("{}/switch", arrow(crowbar)),
        ] {
            let answer = api.request(Method::Post, &path, None).await.unwrap();
            let job = json!({"job_id": "0d6b8a54-3f1e-4c7d-9b60-2ae5d7f4c913"});
            assert_eq!((answer.status, answer.data), (ACCEPTED, Some(job)));
        }
    }

    #[tokio::test]
    async fn the_download_stream_opens_with_the_queue_and_every_live_message_can_be_sent() {
        let api = FakeCoreApi::with_examples().unwrap();
        let downloads = [
            DOWNLOAD_PROGRESS,
            DOWNLOAD_PROGRESS_UNKNOWN_SIZE,
            DOWNLOAD_QUEUE_EMPTY,
        ];
        let arrows = [ARROW_UPSERTED, ARROW_REMOVED];
        let runs = [RUNTIME_SIDE_RUN, RUNTIME_LAST_SIDE_RETURN];
        assert_pushes(&api, DOWNLOAD_PATH, &[DOWNLOAD_QUEUE], &downloads).await;
        assert_pushes(&api, "/v0/arrow", &[], &arrows).await;
        assert_pushes(&api, "/v0/runtime", &[], &runs).await;
    }

    async fn assert_pushes(
        api: &FakeCoreApi,
        path: &str,
        on_open: &[&str],
        sent: &[&str],
    ) {
        let mut stream = api.open_stream(path).await.unwrap();
        let handle = api.wait_stream(path, 0).await;
        sent.iter().for_each(|text| handle.send_text(*text));
        for expected in on_open.iter().chain(sent) {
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
