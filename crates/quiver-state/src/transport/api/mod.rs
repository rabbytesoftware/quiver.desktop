mod raw_fetch;
mod raw_response;
mod retry_config;
mod sleeper;
mod tokio_sleeper;

use serde_json::Value;

use super::envelope::{refusal, Envelope};
use super::http_status::{ACCEPTED, NO_CONTENT};
use crate::core_api::{ApiError, ApiResult, Method};

pub use raw_fetch::RawFetch;
pub use raw_response::RawResponse;
pub use retry_config::RetryConfig;
pub use sleeper::Sleeper;
pub use tokio_sleeper::TokioSleeper;

pub async fn api_request(
    raw: &dyn RawFetch,
    method: Method,
    path: &str,
    body: Option<String>,
    retry: &RetryConfig,
) -> Result<ApiResult<Option<Value>>, ApiError> {
    let attempts = retry.attempts_for(method);
    let mut attempt = 1;
    let mut answer = raw.fetch(method, path, body.clone()).await?;
    while answer.may_be_tried_again() && attempt < attempts {
        retry.sleeper.sleep(retry.backoff(attempt)).await;
        attempt += 1;
        answer = raw.fetch(method, path, body.clone()).await?;
    }
    read_answer(answer)
}

fn read_answer(answer: RawResponse) -> Result<ApiResult<Option<Value>>, ApiError> {
    if answer.may_be_tried_again() {
        return Err(ApiError::unanswered(answer.body, answer.status));
    }
    let status = answer.status;
    let envelope = Envelope::parse(&answer.body);
    let succeeded = envelope.as_ref().is_some_and(|e| e.success);
    let has_no_body = answer.is_ok() && (status == NO_CONTENT || envelope.is_none());
    let is_bare_acknowledgement = status == ACCEPTED && !succeeded;
    if has_no_body || is_bare_acknowledgement {
        return Ok(ApiResult { status, data: None });
    }
    if !answer.is_ok() || !succeeded {
        let status_line = format!("{status} {}", answer.status_text);
        return Err(refusal(envelope, status, status_line));
    }
    let data = envelope.and_then(Envelope::into_answer);
    Ok(ApiResult { status, data })
}

pub async fn core_is_reachable(raw: &dyn RawFetch) -> bool {
    matches!(raw.fetch(Method::Get, "/v0/health", None).await, Ok(res) if res.is_ok())
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::Arc;
    use std::sync::Mutex;
    use std::time::Duration;

    use async_trait::async_trait;

    use super::*;

    struct Script {
        replies: Mutex<VecDeque<Result<RawResponse, ApiError>>>,
        calls: Mutex<u32>,
    }

    impl Script {
        fn new(replies: Vec<Result<RawResponse, ApiError>>) -> Self {
            Self {
                replies: Mutex::new(replies.into()),
                calls: Mutex::new(0),
            }
        }

        fn calls(&self) -> u32 {
            *self.calls.lock().unwrap()
        }
    }

    #[async_trait]
    impl RawFetch for Script {
        async fn fetch(
            &self,
            _m: Method,
            _p: &str,
            _b: Option<String>,
        ) -> Result<RawResponse, ApiError> {
            *self.calls.lock().unwrap() += 1;
            self.replies
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or_else(|| Err(ApiError::transport("script empty")))
        }
    }

    struct Recorder(Mutex<Vec<Duration>>);

    #[async_trait]
    impl Sleeper for Recorder {
        async fn sleep(
            &self,
            d: Duration,
        ) {
            self.0.lock().unwrap().push(d);
        }
    }

    fn res(
        status: u16,
        body: &str,
    ) -> RawResponse {
        RawResponse {
            status,
            status_text: "Text".into(),
            unanswered: false,
            body: body.into(),
        }
    }

    fn no_answer(status: u16) -> RawResponse {
        RawResponse {
            unanswered: true,
            ..res(status, "nobody there")
        }
    }

    #[test]
    fn an_answer_does_not_tell_its_body() {
        assert_eq!(
            format!("{:?}", res(200, "hunter2")),
            r#"RawResponse { status: 200, status_text: "Text", unanswered: false, body: [hidden] }"#
        );
    }

    fn config(attempts: u32) -> (RetryConfig, Arc<Recorder>) {
        let rec = Arc::new(Recorder(Mutex::new(vec![])));
        let cfg = RetryConfig {
            attempts,
            base_delay: Duration::from_millis(100),
            max_delay: Duration::from_millis(1000),
            sleeper: rec.clone(),
        };
        (cfg, rec)
    }

    async fn get(
        script: &Script,
        cfg: &RetryConfig,
    ) -> Result<ApiResult<Option<Value>>, ApiError> {
        api_request(script, Method::Get, "/v0/x", None, cfg).await
    }

    #[tokio::test]
    async fn unwraps_a_successful_envelope() {
        let s = Script::new(vec![Ok(res(
            200,
            r#"{"success":true,"error":null,"data":{"a":1}}"#,
        ))]);
        let out = get(&s, &config(3).0).await.unwrap();
        assert_eq!(out.data, Some(serde_json::json!({"a":1})));
    }

    #[tokio::test]
    async fn an_accepted_change_says_which_row_it_is_about() {
        let named = r#"{"success":true,"namespace":"a@nightly"}"#;
        let raw = Script::new(vec![Ok(res(202, named))]);
        let data = get(&raw, &config(1).0).await.unwrap().data;
        assert_eq!(data, Some(serde_json::json!({"namespace": "a@nightly"})));
    }

    #[tokio::test]
    async fn throws_the_envelope_error_message() {
        let s = Script::new(vec![Ok(res(400, r#"{"success":false,"error":"bad"}"#))]);
        let err = get(&s, &config(3).0).await.unwrap_err();
        assert_eq!((err.status, err.message.as_str()), (400, "bad"));
    }

    #[tokio::test]
    async fn retries_an_idempotent_read_that_got_no_answer_with_capped_backoff() {
        let s = Script::new(vec![
            Ok(no_answer(502)),
            Ok(no_answer(504)),
            Ok(res(200, r#"{"success":true,"data":1}"#)),
        ]);
        let (cfg, rec) = config(8);
        assert_eq!(get(&s, &cfg).await.unwrap().data, Some(Value::from(1)));
        assert_eq!(s.calls(), 3);
        assert_eq!(
            *rec.0.lock().unwrap(),
            vec![Duration::from_millis(100), Duration::from_millis(200)]
        );
    }

    #[tokio::test]
    async fn backoff_never_exceeds_the_max() {
        let s = Script::new((0..6).map(|_| Ok(no_answer(502))).collect());
        let (cfg, rec) = config(6);
        assert!(get(&s, &cfg).await.is_err());
        let slept = rec.0.lock().unwrap().clone();
        assert_eq!(slept.last(), Some(&Duration::from_millis(1000)));
        assert_eq!(slept.len(), 5);
    }

    #[tokio::test]
    async fn does_not_retry_an_unmarked_502() {
        let s = Script::new(vec![Ok(res(
            502,
            r#"{"success":false,"error":"upstream"}"#,
        ))]);
        assert_eq!(get(&s, &config(3).0).await.unwrap_err().status, 502);
        assert_eq!(s.calls(), 1);
    }

    #[tokio::test]
    async fn never_retries_a_mutation_even_when_marked() {
        let s = Script::new(vec![
            Ok(no_answer(502)),
            Ok(res(200, r#"{"success":true}"#)),
        ]);
        let err = api_request(&s, Method::Post, "/v0/x", None, &config(3).0)
            .await
            .unwrap_err();
        assert_eq!(err.status, 502);
        assert_eq!(s.calls(), 1);
    }

    #[tokio::test]
    async fn gives_up_after_the_configured_attempts() {
        let s = Script::new((0..5).map(|_| Ok(no_answer(502))).collect());
        assert!(get(&s, &config(3).0).await.is_err());
        assert_eq!(s.calls(), 3);
    }

    #[tokio::test]
    async fn surfaces_a_404_as_a_terminal_error_with_the_status_line_fallback() {
        let s = Script::new(vec![Ok(res(404, "not json"))]);
        let err = get(&s, &config(3).0).await.unwrap_err();
        assert!(err.is_not_found());
        assert_eq!(err.message, "404 Text");
    }

    #[tokio::test]
    async fn treats_204_and_a_non_envelope_2xx_as_success_with_no_payload() {
        let s = Script::new(vec![
            Ok(res(204, "")),
            Ok(res(200, "null")),
            Ok(res(200, "garbage")),
        ]);
        let cfg = config(3).0;
        for _ in 0..3 {
            assert_eq!(get(&s, &cfg).await.unwrap().data, None);
        }
    }

    #[tokio::test]
    async fn treats_202_as_success_even_with_a_non_envelope_body() {
        let s = Script::new(vec![Ok(res(202, "accepted"))]);
        let out = get(&s, &config(3).0).await.unwrap();
        assert_eq!((out.status, out.data), (202, None));
    }

    #[tokio::test]
    async fn a_202_carrying_an_envelope_keeps_its_ticket() {
        let s = Script::new(vec![Ok(res(
            202,
            r#"{"success":true,"data":{"job_id":"j"}}"#,
        ))]);
        let out = get(&s, &config(3).0).await.unwrap();
        assert_eq!(out.status, 202);
        assert_eq!(out.data, Some(serde_json::json!({"job_id":"j"})));
    }

    #[tokio::test]
    async fn reports_the_status_beside_the_data_so_a_200_noop_differs_from_a_202() {
        let s = Script::new(vec![Ok(res(200, r#"{"success":true}"#))]);
        assert_eq!(get(&s, &config(3).0).await.unwrap().status, 200);
    }

    #[tokio::test]
    async fn a_state_violation_carries_its_status() {
        let s = Script::new(vec![Ok(res(
            409,
            r#"{"success":false,"error":"wrong state"}"#,
        ))]);
        let err = get(&s, &config(3).0).await.unwrap_err();
        assert_eq!((err.status, err.message.as_str()), (409, "wrong state"));
    }

    #[tokio::test]
    async fn reachability_counts_status_only_and_never_retries() {
        let s = Script::new(vec![
            Ok(res(200, "ok not json")),
            Ok(no_answer(502)),
            Err(ApiError::transport("down")),
        ]);
        assert!(core_is_reachable(&s).await);
        assert!(!core_is_reachable(&s).await);
        assert!(!core_is_reachable(&s).await);
        assert_eq!(s.calls(), 3);
    }
}
