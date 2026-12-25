mod route;
mod ws_core_stream;

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use http::{header, Request};
use quiver_core_client::transport::ANSWER_LIMIT;
use quiver_core_client::ConnectionManager;
use quiver_state::core_api::{ApiError, ApiResult, CoreApi, CoreStream, Method, PinnedApi};
use quiver_state::transport::api::{
    api_request, core_is_reachable, RawFetch, RawResponse, RetryConfig,
};
use quiver_state::transport::http_status::{BAD_GATEWAY, GATEWAY_TIMEOUT};
use serde_json::Value;

use self::route::Route;
use self::ws_core_stream::WsCoreStream;

pub struct TransportCoreApi {
    route: Route,
    retry: RetryConfig,
    timeout: Duration,
}

impl TransportCoreApi {
    pub fn new(manager: Arc<ConnectionManager>) -> Self {
        Self {
            route: Route::Active(manager),
            retry: RetryConfig::default(),
            timeout: ANSWER_LIMIT,
        }
    }

    pub fn with_retry(
        mut self,
        retry: RetryConfig,
    ) -> Self {
        self.retry = retry;
        self
    }

    pub fn with_timeout(
        mut self,
        timeout: Duration,
    ) -> Self {
        self.timeout = timeout;
        self
    }
}

fn http_method(method: Method) -> http::Method {
    match method {
        Method::Get => http::Method::GET,
        Method::Post => http::Method::POST,
        Method::Patch => http::Method::PATCH,
        Method::Delete => http::Method::DELETE,
    }
}

fn without_query(path: &str) -> &str {
    path.split_once('?').map_or(path, |(path, _)| path)
}

fn unanswered(
    status: u16,
    body: String,
) -> RawResponse {
    RawResponse {
        status,
        status_text: String::new(),
        unanswered: true,
        body,
    }
}

#[async_trait]
impl RawFetch for TransportCoreApi {
    async fn fetch(
        &self,
        method: Method,
        path: &str,
        body: Option<String>,
    ) -> Result<RawResponse, ApiError> {
        let mut builder = Request::builder()
            .method(http_method(method))
            .uri(format!("quiver://localhost{path}"));
        if body.is_some() {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
        }
        let request = builder
            .body(body.unwrap_or_default().into_bytes())
            .map_err(|e| {
                ApiError::transport(format!("bad request {}: {e}", without_query(path)))
            })?;

        let call = async { self.route.transport().await.request(request).await };
        match tokio::time::timeout(self.timeout, call).await {
            Ok(Ok(resp)) => Ok(RawResponse {
                status: resp.status().as_u16(),
                status_text: resp
                    .status()
                    .canonical_reason()
                    .unwrap_or_default()
                    .to_string(),
                unanswered: false,
                body: String::from_utf8_lossy(resp.body()).into_owned(),
            }),
            Ok(Err(e)) => Ok(unanswered(BAD_GATEWAY, format!("quiver proxy: {e}"))),
            Err(_) => Ok(unanswered(
                GATEWAY_TIMEOUT,
                "quiver.core did not answer in time".into(),
            )),
        }
    }
}

#[async_trait]
impl CoreApi for TransportCoreApi {
    async fn request(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<ApiResult<Option<Value>>, ApiError> {
        let body = body.map(|value| value.to_string());
        api_request(self, method, path, body, &self.retry).await
    }

    async fn open_stream(
        &self,
        path: &str,
    ) -> Result<Box<dyn CoreStream>, ApiError> {
        let transport = self.route.transport().await;
        let socket = transport
            .open_ws(path)
            .await
            .map_err(|e| ApiError::transport(format!("open {}: {e}", without_query(path))))?;
        Ok(Box::new(WsCoreStream::new(socket)))
    }

    async fn pin(&self) -> PinnedApi {
        let connection = self.route.connection().await;
        let host = connection.id.clone();
        let pinned = Arc::new(Self {
            route: Route::Fixed(connection),
            retry: self.retry.clone(),
            timeout: self.timeout,
        });
        PinnedApi {
            host,
            api: pinned.clone(),
            raw: pinned,
        }
    }

    async fn is_reachable(&self) -> bool {
        core_is_reachable(self).await
    }
}
