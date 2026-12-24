//! Device-pairing: trading a one-time code for a bearer token.

use serde::{Deserialize, Serialize};

use super::{checked_address, HttpsOnly};
use crate::transport::http::{named, HttpTransport};
use crate::transport::Transport;
use crate::{malformed, Error, Result};

pub(crate) async fn pair(
    address: &str,
    https_only: &HttpsOnly,
    code: &str,
    device_id: &str,
    label: &str,
) -> Result<(String, String)> {
    let address = checked_address(address, https_only).await?;
    let settled = HttpTransport::new(&address, None);
    match redeem_pairing_code(&settled, code, device_id, label).await {
        Ok(token) => return Ok((address, token)),
        Err(Error::Moved) => https_only.learn(&address),
        Err(error) => return Err(error),
    }
    let address = checked_address(&address, https_only).await?;
    let secure = HttpTransport::new(&address, None);
    let token = redeem_pairing_code(&secure, code, device_id, label).await?;
    Ok((address, token))
}

pub async fn redeem_pairing_code(
    transport: &dyn Transport,
    code: &str,
    device_id: &str,
    label: &str,
) -> Result<String> {
    #[derive(Serialize)]
    struct RedeemRequest<'a> {
        code: &'a str,
        device_id: &'a str,
        label: &'a str,
    }
    #[derive(Deserialize)]
    struct SessionTokenDTO {
        token: String,
    }
    #[derive(Deserialize)]
    struct RedeemEnvelope {
        data: Option<SessionTokenDTO>,
    }

    let body = serde_json::to_vec(&RedeemRequest {
        code,
        device_id,
        label,
    })
    .map_err(|e| Error::Pairing(format!("pairing: build request: {e}")))?;

    let req = ::http::Request::builder()
        .method("POST")
        .uri("quiver://localhost/v0/auth/pairing/redeem")
        .header("content-type", "application/json")
        .body(body)
        .map_err(|e| Error::Pairing(format!("pairing: build request: {e}")))?;

    let resp = match transport.request(req).await {
        Ok(resp) => resp,
        Err(error) => return Err(refused(named(error).await)),
    };

    if !resp.status().is_success() {
        return Err(Error::Pairing(format!(
            "pairing failed: status {}",
            resp.status()
        )));
    }

    let envelope: RedeemEnvelope = serde_json::from_slice(resp.body())
        .map_err(|e| Error::Pairing(format!("pairing: malformed response: {}", malformed(&e))))?;

    envelope
        .data
        .map(|d| d.token)
        .ok_or_else(|| Error::Pairing("pairing failed: no token in response".into()))
}

fn refused(error: Error) -> Error {
    match error {
        Error::Certificate { .. } | Error::Moved => error,
        _ => Error::Pairing(format!("pairing: {error}")),
    }
}
