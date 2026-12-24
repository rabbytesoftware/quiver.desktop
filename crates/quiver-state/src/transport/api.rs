//! The response envelope and retry rules of `src/lib/transport/api.ts`, over a raw fetch.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::Value;

use super::envelope::{refusal, Envelope};
use crate::core_api::{ApiError, ApiResult, Method};
use crate::hidden::Hidden;

const ACCEPTED: u16 = 202;
const NO_CONTENT: u16 = 204;
const MAX_DOUBLINGS: u32 = 20;

/// Header the shell's proxy sets when ITS upstream is down (as opposed to the daemon answering 502).
pub const PROXY_ERROR_HEADER: &str = "x-quiver-proxy";

#[derive(Clone)]
pub struct RawResponse {
    pub status: u16,
    pub status_text: String,
    pub proxy_error: bool,
    pub body: String,
}

impl fmt::Debug for RawResponse {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let Self {
            status,
            status_text,
            proxy_error,
            body: _,
        } = self;
        f.debug_struct("RawResponse")
            .field("status", status)
            .field("status_text", status_text)
            .field("proxy_error", proxy_error)
            .field("body", &Hidden)
            .finish()
    }
}

impl RawResponse {
    fn is_ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    fn is_proxy_failure(&self) -> bool {
        (self.status == 502 || self.status == 504) && self.proxy_error
    }
}

#[async_trait]
pub trait RawFetch: Send + Sync {
    /// Err only when no answer came back at all.
    async fn fetch(
        &self,
        method: Method,
        path: &str,
        body: Option<String>,
    ) -> Result<RawResponse, ApiError>;
}

#[async_trait]
pub trait Sleeper: Send + Sync {
    async fn sleep(
        &self,
        duration: Duration,
    );
}

pub struct TokioSleeper;

#[async_trait]
impl Sleeper for TokioSleeper {
    async fn sleep(
        &self,
        duration: Duration,
    ) {
        tokio::time::sleep(duration).await;
    }
}

#[derive(Clone)]
pub struct RetryConfig {
    pub attempts: u32,
    pub base_delay: Duration,
    pub max_delay: Duration,
    pub sleeper: Arc<dyn Sleeper>,
}

impl RetryConfig {
    fn attempts_for(
        &self,
        method: Method,
    ) -> u32 {
        if method != Method::Get {
            return 1;
        }
        self.attempts.max(1)
    }

    fn backoff(
        &self,
        attempt: u32,
    ) -> Duration {
        let doublings = (attempt - 1).min(MAX_DOUBLINGS);
        self.base_delay
            .saturating_mul(1 << doublings)
            .min(self.max_delay)
    }
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            attempts: 8,
            base_delay: Duration::from_millis(100),
            max_delay: Duration::from_millis(1000),
            sleeper: Arc::new(TokioSleeper),
        }
    }
}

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
    while answer.is_proxy_failure() && attempt < attempts {
        retry.sleeper.sleep(retry.backoff(attempt)).await;
        attempt += 1;
        answer = raw.fetch(method, path, body.clone()).await?;
    }
    read_answer(answer)
}

fn read_answer(answer: RawResponse) -> Result<ApiResult<Option<Value>>, ApiError> {
    if answer.is_proxy_failure() {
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
    let data = envelope.and_then(|e| e.data);
    Ok(ApiResult { status, data })
}

/// `GET /v0/health`, once, no retry. The daemon's health body is not enveloped, so only the status counts.
pub async fn core_is_reachable(raw: &dyn RawFetch) -> bool {
    matches!(raw.fetch(Method::Get, "/v0/health", None).await, Ok(res) if res.is_ok())
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::Mutex;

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
            proxy_error: false,
            body: body.into(),
        }
    }

    fn proxy(status: u16) -> RawResponse {
        RawResponse {
            proxy_error: true,
            ..res(status, "proxy down")
        }
    }

    #[test]
    fn an_answer_does_not_tell_its_body() {
        assert_eq!(
            format!("{:?}", res(200, "hunter2")),
            r#"RawResponse { status: 200, status_text: "Text", proxy_error: false, body: [hidden] }"#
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
    async fn throws_the_envelope_error_message() {
        let s = Script::new(vec![Ok(res(400, r#"{"success":false,"error":"bad"}"#))]);
        let err = get(&s, &config(3).0).await.unwrap_err();
        assert_eq!((err.status, err.message.as_str()), (400, "bad"));
    }

    #[tokio::test]
    async fn retries_an_idempotent_read_on_a_proxy_marked_502_with_capped_backoff() {
        let s = Script::new(vec![
            Ok(proxy(502)),
            Ok(proxy(504)),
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
        let s = Script::new((0..6).map(|_| Ok(proxy(502))).collect());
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
        let s = Script::new(vec![Ok(proxy(502)), Ok(res(200, r#"{"success":true}"#))]);
        let err = api_request(&s, Method::Post, "/v0/x", None, &config(3).0)
            .await
            .unwrap_err();
        assert_eq!(err.status, 502);
        assert_eq!(s.calls(), 1);
    }

    #[tokio::test]
    async fn gives_up_after_the_configured_attempts() {
        let s = Script::new((0..5).map(|_| Ok(proxy(502))).collect());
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
            Ok(proxy(502)),
            Err(ApiError::transport("down")),
        ]);
        assert!(core_is_reachable(&s).await);
        assert!(!core_is_reachable(&s).await);
        assert!(!core_is_reachable(&s).await);
        assert_eq!(s.calls(), 3);
    }
}
