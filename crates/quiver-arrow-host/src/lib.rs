#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod csp;
mod error;
mod handler;
mod hosts;
mod inject;
mod message;
mod page_messages;
mod protocol;
mod redirects;
mod upstream;
mod uri;
mod ws;
mod ws_session;

pub use csp::{harden, ARROW_CSP};
pub use error::{Error, Result};
pub use hosts::{arrow_host, host_label, ArrowHosts};
pub use inject::inject_shim;
pub use message::{ArrowRequest, ArrowResponse, Headers};
pub use page_messages::{
    HostToWindow, PageBounds, ProtocolRequest, ProtocolResponse, WindowToHost,
};
pub use protocol::ProtocolService;
pub use redirects::PageAnswers;
pub use upstream::{ArrowUpstream, WsRelay};
pub use uri::{app_url, daemon_path, encode_namespace, host_of, is_safe_ws_path};
pub use ws::{ws_key, ws_target};
pub use ws_session::WsSession;

pub const SCHEME: &str = "arrow-app";

pub const SHIM_PATH: &str = "/__arrow/shim.js";

pub const SHIM_JS: &str = include_str!("../assets/shim.js");
