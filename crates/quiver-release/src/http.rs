use reqwest::StatusCode;

use crate::page::percent_decode;
use crate::{Error, Result};

const USER_AGENT: &str = concat!("quiver.desktop/", env!("CARGO_PKG_VERSION"));

const REQUEST_TIMEOUT_SECS: u64 = 15;
const EXCERPT_CHARS: usize = 200;

pub(crate) fn client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|err| Error::Offline(err.to_string()))
}

fn status_error(
    status: StatusCode,
    body: &str,
) -> Error {
    let detail = format!("GitHub answered {status}: {body}");
    match status {
        StatusCode::FORBIDDEN | StatusCode::TOO_MANY_REQUESTS => Error::RateLimited(detail),
        StatusCode::NOT_FOUND => Error::NoRelease(detail),
        _ => Error::Http(detail),
    }
}

pub(crate) async fn get_page(
    http: &reqwest::Client,
    url: &str,
) -> Result<reqwest::Response> {
    http.get(url)
        .send()
        .await
        .map_err(|err| Error::Offline(err.to_string()))
}

pub(crate) async fn page_body(response: reqwest::Response) -> Result<String> {
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|err| Error::Offline(err.to_string()))?;
    if !status.is_success() {
        let excerpt: String = body.chars().take(EXCERPT_CHARS).collect();
        return Err(status_error(status, &excerpt));
    }
    Ok(body)
}

pub(crate) async fn latest_tag(
    http: &reqwest::Client,
    origin: &str,
    repo: &str,
) -> Result<String> {
    let response = get_page(http, &format!("{origin}/{repo}/releases/latest")).await?;
    let status = response.status();
    if !status.is_redirection() {
        let err = match page_body(response).await {
            Err(err) => err,
            Ok(_) => Error::Malformed("the latest release did not redirect".into()),
        };
        return Err(err);
    }
    response
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|location| location.to_str().ok())
        .and_then(|location| location.split_once("/releases/tag/"))
        .map(|(_, tag)| percent_decode(tag))
        .filter(|tag| !tag.is_empty())
        .ok_or_else(|| Error::NoRelease("the repository has no published release".into()))
}
