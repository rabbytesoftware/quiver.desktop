use async_trait::async_trait;
use quiver_state::core_api::{ApiError, ApiResult, Method};
use quiver_state::transport::api::{api_request, RawFetch, RawResponse, RetryConfig};
use serde_json::{json, Value};

use super::example::Check;

type Answer = Result<ApiResult<Option<Value>>, ApiError>;

pub const CHECKS: &[Check] = &[
    ("accepted_job.json", |example| {
        let accepted = ApiResult {
            status: 202,
            data: Some(json!({"job_id": "0d6b8a54-3f1e-4c7d-9b60-2ae5d7f4c913"})),
        };
        let body = format!(r#"{{"success": true, "data": {example}}}"#);
        assert_eq!(answer(202, &body), Ok(accepted));
    }),
    ("error.json", |example| {
        let detail = json!({"namespaces": ["github.com/acme/site@stable"]});
        let expected = refused(
            "other arrows depend on this arrow",
            "dependents_exist",
            detail,
        );
        assert_eq!(answer(422, example), Err(expected));
    }),
    ("error_extension_removal_failed.json", |example| {
        let detail = json!({
            "message": "exit status 1",
            "namespaces": ["github.com/acme/crowbar-linear@stable"],
            "removed": ["github.com/acme/crowbar-jira@stable"],
        });
        let expected = refused(
            "an extension could not be removed",
            "extension_removal_failed",
            detail,
        );
        assert_eq!(answer(422, example), Err(expected));
    }),
    ("error_method_running.json", |example| {
        let expected = refused(
            "another method is already running beside the arrow",
            "method_running",
            json!({"method": "backup"}),
        );
        assert_eq!(answer(422, example), Err(expected));
    }),
    ("error_without_detail.json", |example| {
        let expected = ApiError {
            code: Some("not_found".into()),
            ..ApiError::new("not found", 404)
        };
        assert_eq!(answer(404, example), Err(expected));
    }),
    ("error_without_code.json", |example| {
        let expected = ApiError::new("body must be a json object with a q field", 400);
        assert_eq!(answer(400, example), Err(expected));
    }),
];

struct Canned(RawResponse);

#[async_trait]
impl RawFetch for Canned {
    async fn fetch(
        &self,
        _method: Method,
        _path: &str,
        _body: Option<String>,
    ) -> Result<RawResponse, ApiError> {
        Ok(self.0.clone())
    }
}

fn answer(
    status: u16,
    body: &str,
) -> Answer {
    let canned = Canned(RawResponse {
        status,
        status_text: "Status".into(),
        proxy_error: false,
        body: body.into(),
    });
    let retry = RetryConfig::default();
    let request = api_request(&canned, Method::Post, "/v0/any", None, &retry);
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(request)
}

fn refused(
    message: &str,
    code: &str,
    detail: Value,
) -> ApiError {
    ApiError {
        code: Some(code.into()),
        detail: Some(Box::new(detail)),
        ..ApiError::new(message, 422)
    }
}
