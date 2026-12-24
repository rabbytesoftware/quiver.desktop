//! The `arrow-app` URI scheme: every request an arrow's page makes.

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use http::Uri;

use crate::csp::harden;
use crate::hosts::ArrowHosts;
use crate::inject::inject_shim;
use crate::message::{ArrowRequest, ArrowResponse};
use crate::redirects::{
    is_same_page, left_page, loads_page, moved_page, redirected, Onward, MOST_REDIRECTS,
};
use crate::upstream::ArrowUpstream;
use crate::uri::{daemon_path, host_of};
use crate::{SHIM_JS, SHIM_PATH};

/// Same bound as the `quiver://` proxy; shorter under test so a hung
/// upstream does not stall the suite.
#[cfg(not(test))]
const ARROW_TIMEOUT: Duration = Duration::from_secs(300);
#[cfg(test)]
const ARROW_TIMEOUT: Duration = Duration::from_millis(500);

/// Headers that must not travel from an arrow's page to the daemon.
const STRIPPED: [&str; 6] = [
    "origin",
    "referer",
    "cookie",
    "authorization",
    "host",
    "accept-encoding",
];

const OWN_PATHS: &str = "/__arrow/";
const BAD_REQUEST: u16 = 400;
const NOT_FOUND: u16 = 404;
const BAD_GATEWAY: u16 = 502;
const TIMED_OUT: u16 = 504;

fn plain(
    status: u16,
    body: &str,
) -> ArrowResponse {
    let mut resp = ArrowResponse::new(status, body.as_bytes().to_vec());
    resp.headers
        .set("content-type", "text/plain; charset=utf-8");
    harden(&mut resp);
    resp
}

fn shim_response(method: &str) -> ArrowResponse {
    let body = if method.eq_ignore_ascii_case("HEAD") {
        Vec::new()
    } else {
        SHIM_JS.as_bytes().to_vec()
    };
    let mut resp = ArrowResponse::new(200, body);
    resp.headers.set("content-type", "text/javascript");
    resp.headers.set("cache-control", "no-store");
    harden(&mut resp);
    resp
}

fn is_html(resp: &ArrowResponse) -> bool {
    resp.headers
        .get("content-type")
        .is_some_and(|v| v.to_ascii_lowercase().starts_with("text/html"))
}

/// True when a path segment could climb out of the arrow's namespace once the
/// daemon (or anything between) decodes or normalises it. Checked on the path
/// only: `..` is ordinary in a query string.
fn has_dot_segment(path: &str) -> bool {
    path.contains('\\')
        || path.split('/').any(|segment| {
            let lower = segment.to_ascii_lowercase();
            segment == ".." || lower.contains("%2e") || lower.contains("%5c")
        })
}

fn forward(
    namespace: &str,
    uri: &Uri,
    req: ArrowRequest,
) -> ArrowRequest {
    let path_and_query = uri.path_and_query().map(|p| p.as_str()).unwrap_or("/");
    let mut headers = req.headers;
    for name in STRIPPED {
        headers.remove(name);
    }
    headers.set("accept-encoding", "identity");
    ArrowRequest {
        method: req.method,
        uri: daemon_path(namespace, path_and_query),
        headers,
        body: req.body,
    }
}

pub async fn handle_request<F>(
    upstream: F,
    hosts: &ArrowHosts,
    req: ArrowRequest,
) -> ArrowResponse
where
    F: Future<Output = Arc<dyn ArrowUpstream>>,
{
    let host = req.uri.parse::<Uri>().ok().and_then(|uri| host_of(&uri));
    let Some(host) = host else {
        return plain(BAD_REQUEST, "bad arrow host");
    };
    let Some(namespace) = hosts.namespace_for(&host) else {
        return plain(NOT_FOUND, "unknown arrow");
    };
    let answered = async { follow(upstream.await.as_ref(), &namespace, req).await };
    tokio::time::timeout(ARROW_TIMEOUT, answered)
        .await
        .unwrap_or_else(|_| plain(TIMED_OUT, "the arrow did not answer in time"))
}

async fn follow(
    upstream: &dyn ArrowUpstream,
    namespace: &str,
    first: ArrowRequest,
) -> ArrowResponse {
    let mut request = first.clone();
    for _ in 0..=MOST_REDIRECTS {
        let resp = visit(upstream, namespace, request.clone()).await;
        match Onward::of(&resp, &request.uri, namespace) {
            Onward::Stay if is_same_page(&first.uri, &request.uri) => return resp,
            Onward::Stay => return arrived(&first, &request.uri, resp),
            Onward::Inside(next) => request = redirected(request, resp.status, next),
            Onward::Outside(site) => return left_for(&first, &site),
        }
    }
    plain(BAD_GATEWAY, "the arrow redirected too many times")
}

fn arrived(
    first: &ArrowRequest,
    address: &str,
    resp: ArrowResponse,
) -> ArrowResponse {
    if loads_page(first) {
        return moved_page(address);
    }
    resp
}

fn left_for(
    first: &ArrowRequest,
    site: &str,
) -> ArrowResponse {
    if loads_page(first) {
        return left_page(site);
    }
    plain(BAD_GATEWAY, "the arrow redirected to another site")
}

async fn visit(
    upstream: &dyn ArrowUpstream,
    namespace: &str,
    req: ArrowRequest,
) -> ArrowResponse {
    let Ok(uri) = req.uri.parse::<Uri>() else {
        return plain(BAD_REQUEST, "bad arrow path");
    };
    if let Some(resp) = own_answer(&req.method, uri.path()) {
        return resp;
    }
    let mut resp = match upstream.request(forward(namespace, &uri, req)).await {
        Ok(resp) => resp,
        Err(e) => return plain(BAD_GATEWAY, &format!("quiver proxy: {e}")),
    };
    if resp.is_success() && is_html(&resp) {
        resp.headers.remove("content-length");
        resp.body = inject_shim(&resp.body);
    }
    harden(&mut resp);
    resp
}

fn own_answer(
    method: &str,
    path: &str,
) -> Option<ArrowResponse> {
    if has_dot_segment(path) {
        return Some(plain(BAD_REQUEST, "bad arrow path"));
    }
    if path == SHIM_PATH {
        return Some(shim_response(method));
    }
    path.starts_with(OWN_PATHS)
        .then(|| plain(NOT_FOUND, "not found"))
}

#[cfg(test)]
#[path = "handler_tests.rs"]
mod tests;
