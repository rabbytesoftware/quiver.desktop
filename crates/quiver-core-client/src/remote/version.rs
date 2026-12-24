//! Version negotiation with a freshly dialled peer.

use ::http::{Request, Response};
use serde::Deserialize;

use crate::transport::http::named;
use crate::transport::Transport;
use crate::{Error, Result};

const KNOWN: [&str; 1] = ["v0"];

#[derive(Deserialize)]
struct VersionApi {
    supported: Vec<String>,
}

#[derive(Deserialize)]
struct VersionData {
    api: VersionApi,
}

#[derive(Deserialize)]
struct VersionEnvelope {
    data: Option<VersionData>,
}

pub(super) async fn negotiate_version(transport: &dyn Transport) -> Result<String> {
    let request = Request::builder()
        .method("GET")
        .uri("quiver://localhost/versions")
        .body(Vec::new())
        .map_err(|error| Error::Protocol(error.to_string()))?;
    let error = match transport.request(request).await {
        Ok(answer) => return Ok(version_in(&answer)),
        Err(error) => named(error).await,
    };
    match error {
        Error::Certificate { .. } | Error::OnlyOverHttps { .. } => Err(error),
        _ => Ok(KNOWN[0].to_owned()),
    }
}

fn version_in(answer: &Response<Vec<u8>>) -> String {
    let supported = supported_by(answer).unwrap_or_default();
    let known = KNOWN
        .iter()
        .rev()
        .find(|known| supported.iter().any(|version| version == *known));
    (*known.unwrap_or(&KNOWN[0])).to_owned()
}

fn supported_by(answer: &Response<Vec<u8>>) -> Option<Vec<String>> {
    if !answer.status().is_success() {
        return None;
    }
    let envelope: VersionEnvelope = serde_json::from_slice(answer.body()).ok()?;
    Some(envelope.data?.api.supported)
}
