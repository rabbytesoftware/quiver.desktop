//! The slice of the daemon's JSON envelope API the announce needs (port of
//! `apiRequest` / `apiFetch` in `src/lib/transport/api.ts`).

use http::{Request, StatusCode};
use serde::Deserialize;

use crate::transport::Transport;
use crate::{malformed, Error, Result};

#[derive(Default, Deserialize)]
struct Envelope {
    #[serde(default)]
    success: bool,
    error: Option<String>,
    code: Option<String>,
    detail: Option<Box<serde_json::Value>>,
    data: Option<serde_json::Value>,
}

fn build_request(
    method: &str,
    path: &str,
    json: Option<serde_json::Value>,
) -> Result<Request<Vec<u8>>> {
    let mut builder = Request::builder()
        .method(method)
        .uri(format!("quiver://localhost{path}"));
    if json.is_some() {
        builder = builder.header("content-type", "application/json");
    }
    let body = json.map_or_else(|| Ok(Vec::new()), |value| serde_json::to_vec(&value));
    let body = body.map_err(|e| Error::Protocol(e.to_string()))?;
    builder
        .body(body)
        .map_err(|e| Error::Protocol(e.to_string()))
}

fn status_line(status: StatusCode) -> String {
    format!(
        "{} {}",
        status.as_u16(),
        status.canonical_reason().unwrap_or_default()
    )
}

pub(super) async fn call(
    transport: &dyn Transport,
    method: &str,
    path: &str,
    json: Option<serde_json::Value>,
) -> Result<Option<serde_json::Value>> {
    let resp = transport
        .request(build_request(method, path, json)?)
        .await?;
    let status = resp.status();
    let envelope = serde_json::from_slice::<Envelope>(resp.body()).ok();
    let is_bare = status == StatusCode::NO_CONTENT || envelope.is_none();
    if status.is_success() && is_bare {
        return Ok(None);
    }
    let envelope = envelope.unwrap_or_default();
    if status.is_success() && envelope.success {
        return Ok(envelope.data);
    }
    if status == StatusCode::ACCEPTED {
        return Ok(None);
    }
    Err(Error::Api {
        status: status.as_u16(),
        message: envelope.error.unwrap_or_else(|| status_line(status)),
        code: envelope.code,
        detail: envelope.detail,
    })
}

pub(super) async fn fetch<T: serde::de::DeserializeOwned>(
    transport: &dyn Transport,
    path: &str,
) -> Result<T> {
    let data = call(transport, "GET", path, None).await?;
    serde_json::from_value(data.unwrap_or(serde_json::Value::Null)).map_err(|e| {
        let place = malformed(&e);
        Error::Protocol(format!("unexpected response from {path}: {place}"))
    })
}

#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use http::Response;
    use serde_json::json;

    use super::*;
    use crate::transport::WsStream;

    struct Answers(u16, serde_json::Value);

    #[async_trait]
    impl Transport for Answers {
        async fn request(
            &self,
            _: Request<Vec<u8>>,
        ) -> Result<Response<Vec<u8>>> {
            Ok(Response::builder()
                .status(self.0)
                .body(self.1.to_string().into_bytes())
                .unwrap())
        }

        async fn open_ws(
            &self,
            path: &str,
        ) -> Result<WsStream> {
            Err(Error::Protocol(path.into()))
        }
    }

    #[tokio::test]
    async fn a_refusal_keeps_the_code_and_the_detail_core_gave() {
        let body = json!({
            "success": false, "error": "other arrows depend on this arrow",
            "code": "dependents_exist", "detail": {"namespaces": ["a@stable"]}
        });
        let refused = call(&Answers(409, body), "DELETE", "/v0/arrow/b", None).await;
        let Err(Error::Api {
            status,
            message,
            code,
            detail,
        }) = refused
        else {
            panic!("a refusal");
        };
        assert_eq!(
            (status, message.as_str(), code.as_deref(), detail),
            (
                409,
                "other arrows depend on this arrow",
                Some("dependents_exist"),
                Some(Box::new(json!({"namespaces": ["a@stable"]})))
            )
        );
    }

    #[tokio::test]
    async fn an_answer_without_an_envelope_reads_as_its_status_line() {
        let refused = call(&Answers(404, json!("gone")), "GET", "/v0/x", None).await;
        assert_eq!(
            refused.unwrap_err().to_string(),
            "404 Not Found (status 404)"
        );
    }
}
