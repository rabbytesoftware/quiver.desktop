//! Scoping the WebSocket paths arrow pages use (through the shell).
//!
//! Arrow sockets must only ever reach their own surface, so the path is built
//! from the registered host, never from the page.

use crate::hosts::ArrowHosts;
use crate::uri::{daemon_path, is_safe_ws_path};
use crate::{Error, Result};

/// The daemon path an arrow's WebSocket may open: always `/v0/ui/<its ns>/...`.
pub fn ws_target(
    hosts: &ArrowHosts,
    host: &str,
    path: &str,
) -> Result<String> {
    let namespace = hosts
        .namespace_for(host)
        .ok_or_else(|| Error::UnknownHost(host.to_string()))?;
    if !is_safe_ws_path(path) {
        return Err(Error::UnsafeWsPath);
    }
    Ok(daemon_path(&namespace, path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_requires_a_registered_host_and_a_safe_path() {
        let hosts = ArrowHosts::new();
        let host = hosts.register("local", "github.com/user/chat");

        assert_eq!(
            ws_target(&hosts, &host, "/ws?username=bob").unwrap(),
            "/v0/ui/github.com%2Fuser%2Fchat/ws?username=bob"
        );
        assert!(ws_target(&hosts, "deadbeef", "/ws").is_err());
        for bad in ["/../v0/health", "//evil", "/a%2e%2e/b", "ws"] {
            assert!(ws_target(&hosts, &host, bad).is_err(), "{bad}");
        }
    }
}
