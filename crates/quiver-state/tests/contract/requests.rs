use std::collections::BTreeMap;

use async_trait::async_trait;
use quiver_state::core_api::{ApiError, ApiResult, Method};
use quiver_state::dto::download::DownloadMoveRequestDto;
use quiver_state::dto::search::DiscoverRequestDto;
use quiver_state::dto::switch_request::SwitchRequestDto;
use quiver_state::transport::api::{api_request, RawFetch, RawResponse, RetryConfig};
use serde_json::{json, Value};

use super::example::{read, text};

struct Answer(RawResponse);

#[async_trait]
impl RawFetch for Answer {
    async fn fetch(
        &self,
        _method: Method,
        _path: &str,
        _body: Option<String>,
    ) -> Result<RawResponse, ApiError> {
        Ok(self.0.clone())
    }
}

async fn answer(
    status: u16,
    body: String,
) -> Result<ApiResult<Option<Value>>, ApiError> {
    let response = RawResponse {
        status,
        status_text: "Status".into(),
        proxy_error: false,
        body,
    };
    api_request(
        &Answer(response),
        Method::Post,
        "/v0/any",
        None,
        &RetryConfig::default(),
    )
    .await
}

async fn refusal(
    status: u16,
    name: &str,
) -> ApiError {
    answer(status, text(name)).await.expect_err(name)
}

#[test]
fn requests_are_sent_as_the_examples() {
    let position = DownloadMoveRequestDto { position: 2 };
    let switch = SwitchRequestDto {
        selector: "nightly".into(),
        variables: BTreeMap::new(),
    };
    let discover = DiscoverRequestDto {
        q: "jira".into(),
        extends: Some("github.com/char2cs/crowbar".into()),
        extension_type: Some("extension".into()),
    };
    for (name, sent) in [
        ("download_move_request.json", json!(position)),
        ("switch_request.json", json!(switch)),
        ("discover_request.json", json!(discover)),
    ] {
        assert_eq!(read::<Value>(name), sent, "{name}");
    }
}

#[tokio::test]
async fn an_accepted_request_keeps_its_job() {
    let job: Value = read("accepted_job.json");
    let body = json!({"success": true, "data": &job}).to_string();
    let accepted = answer(202, body).await.unwrap();
    assert_eq!(accepted.status, 202);
    assert_eq!(accepted.data.unwrap()["job_id"], job["job_id"]);
}

#[tokio::test]
async fn a_refusal_reads_its_code_and_what_it_is_about() {
    let needed = json!({"namespaces": ["github.com/acme/site@stable"]});
    let kept = json!({
        "message": "exit status 1",
        "namespaces": ["github.com/acme/crowbar-linear@stable"],
        "removed": ["github.com/acme/crowbar-jira@stable"],
    });
    for (name, status, code, detail) in [
        ("error.json", 422, Some("dependents_exist"), Some(needed)),
        (
            "error_extension_removal_failed.json",
            422,
            Some("extension_removal_failed"),
            Some(kept),
        ),
        (
            "error_method_running.json",
            422,
            Some("method_running"),
            Some(json!({"method": "backup"})),
        ),
        ("error_without_detail.json", 404, Some("not_found"), None),
        ("error_without_code.json", 400, None, None),
    ] {
        let err = refusal(status, name).await;
        assert_eq!((err.status, err.code.as_deref()), (status, code), "{name}");
        assert_eq!(err.detail.as_deref(), detail.as_ref(), "{name}");
        assert!(!err.message.is_empty(), "{name}");
    }
}
