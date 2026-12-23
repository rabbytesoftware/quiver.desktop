use serde_json::Value;

use super::{FakeCoreApi, Method};

macro_rules! example {
    ($file:literal) => {
        include_str!(concat!("../../tests/fixtures/contract/", $file))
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

const OK: u16 = 200;
const ACCEPTED: u16 = 202;
const DOWNLOAD_PATH: &str = "/v0/download";

const ANSWERS: &[(Method, &str, u16, &str)] = &[
    (
        Method::Get,
        DOWNLOAD_PATH,
        OK,
        example!("download_list.json"),
    ),
    (Method::Get, "/v0/arrow", OK, example!("arrow_list.json")),
    (
        Method::Get,
        "/v0/arrow/github.com%2Facme%2Fgame%40stable",
        OK,
        example!("arrow_detail.json"),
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
        example!("accepted_job.json"),
    ),
    (
        Method::Post,
        "/v0/runtime/github.com%2Facme%2Fblender%40stable/install",
        ACCEPTED,
        example!("accepted_job.json"),
    ),
    (
        Method::Post,
        "/v0/runtime/github.com%2Fchar2cs%2Fcrowbar%40stable/update",
        ACCEPTED,
        example!("accepted_job.json"),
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
        fake.greet(DOWNLOAD_PATH, DOWNLOAD_QUEUE);
        Ok(fake)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core_api::{CoreApi, CoreApiExt, StreamEvent};
    use crate::dto::arrow::{ArrowDetailDto, ArrowListResponseItemDto};
    use crate::dto::collection::CollectionDetailDto;
    use crate::dto::download::DownloadQueueDto;
    use crate::dto::home::HomeDto;
    use crate::dto::platform::PlatformDto;
    use crate::dto::search::SearchResultDto;
    use crate::dto::usage::UsageDto;
    use crate::namespace::encode_uri_component;

    fn message(text: &str) -> StreamEvent {
        StreamEvent::Message(text.into())
    }

    #[tokio::test]
    async fn every_read_answers_with_a_body_desktop_decodes() {
        let api = FakeCoreApi::with_examples().unwrap();
        let queue: DownloadQueueDto = api.get("/v0/download").await.unwrap();
        assert_eq!(queue.jobs.unwrap().len(), 2);
        let library: Vec<ArrowListResponseItemDto> =
            api.get("/v0/arrow?user_installed=true").await.unwrap();
        assert_eq!(library.len(), 3);
        let found: Vec<SearchResultDto> = api
            .get("/v0/search?q=jira&limit=100&os=linux%2Famd64")
            .await
            .unwrap();
        assert_eq!(found.len(), 3);
        let home: HomeDto = api.get("/v0/home").await.unwrap();
        assert_eq!(home.shelves.unwrap()[0].id, "popular");
        let host: PlatformDto = api.get("/v0/system/platform").await.unwrap();
        assert_eq!(host.platform, "linux/amd64");
    }

    #[tokio::test]
    async fn each_arrow_and_collection_answers_under_its_own_name() {
        let api = FakeCoreApi::with_examples().unwrap();
        for namespace in [
            "github.com/acme/game@stable",
            "github.com/char2cs/crowbar@stable",
            "github.com/acme/crowbar-jira@stable",
        ] {
            let path = format!("/v0/arrow/{}", encode_uri_component(namespace));
            let detail: ArrowDetailDto = api.get(&path).await.unwrap();
            assert_eq!(detail.namespace, namespace);
        }
        let namespace = "github.com/acme/collection";
        let path = format!("/v0/collection/{}", encode_uri_component(namespace));
        let collection: CollectionDetailDto = api.get(&path).await.unwrap();
        assert_eq!(collection.namespace, namespace);
        let game = encode_uri_component("github.com/acme/game@stable");
        let usage: UsageDto = api.get(&format!("/v0/arrow/{game}/usage")).await.unwrap();
        assert_eq!(usage.files, 1204);
    }

    #[tokio::test]
    async fn install_update_and_switch_are_accepted_with_a_job() {
        let api = FakeCoreApi::with_examples().unwrap();
        let crowbar = encode_uri_component("github.com/char2cs/crowbar@stable");
        let blender = encode_uri_component("github.com/acme/blender@stable");
        for path in [
            format!("/v0/runtime/{blender}/install"),
            format!("/v0/runtime/{crowbar}/update"),
            format!("/v0/arrow/{crowbar}/switch"),
        ] {
            let answer = api.request(Method::Post, &path, None).await.unwrap();
            assert_eq!(answer.status, ACCEPTED, "{path}");
            assert!(answer.data.unwrap()["job_id"].is_string(), "{path}");
        }
    }

    #[tokio::test]
    async fn the_download_stream_starts_with_the_queue_and_goes_on_by_hand() {
        let api = FakeCoreApi::with_examples().unwrap();
        let mut stream = api.open_stream(DOWNLOAD_PATH).await.unwrap();
        let handle = api.wait_stream(DOWNLOAD_PATH, 0).await;
        handle.send_text(DOWNLOAD_PROGRESS);
        handle.send_text(DOWNLOAD_QUEUE_EMPTY);
        assert_eq!(stream.next().await, message(DOWNLOAD_QUEUE));
        assert_eq!(stream.next().await, message(DOWNLOAD_PROGRESS));
        assert_eq!(stream.next().await, message(DOWNLOAD_QUEUE_EMPTY));
    }

    #[tokio::test]
    async fn a_route_without_an_example_answers_a_plain_404() {
        let api = FakeCoreApi::with_examples().unwrap();
        let err = api.get_json("/v0/unknown").await.unwrap_err();
        assert_eq!((err.status, err.code), (404, None));
    }
}
