//! Version negotiation with a freshly dialled peer.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::Deserialize;

use super::new_route::NewRoute;
use crate::transport::Transport;

#[derive(Debug, Default)]
pub struct MissingRoutes {
    by_host: Mutex<HashMap<String, HashSet<NewRoute>>>,
}

impl MissingRoutes {
    fn lock(&self) -> MutexGuard<'_, HashMap<String, HashSet<NewRoute>>> {
        self.by_host.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn remember(
        &self,
        host: &str,
        route: NewRoute,
    ) {
        self.lock()
            .entry(host.to_string())
            .or_default()
            .insert(route);
    }

    pub fn is_missing(
        &self,
        host: &str,
        route: NewRoute,
    ) -> bool {
        self.lock()
            .get(host)
            .is_some_and(|routes| routes.contains(&route))
    }

    pub fn forget(
        &self,
        host: &str,
    ) {
        self.lock().remove(host);
    }
}

pub(super) async fn negotiate_version(transport: &dyn Transport) -> String {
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

    let req = match ::http::Request::builder()
        .method("GET")
        .uri("quiver://localhost/versions")
        .body(Vec::new())
    {
        Ok(r) => r,
        Err(_) => return "v0".into(),
    };

    let resp = match transport.request(req).await {
        Ok(r) => r,
        Err(_) => return "v0".into(),
    };

    if !resp.status().is_success() {
        return "v0".into();
    }

    let env = match serde_json::from_slice::<VersionEnvelope>(resp.body()) {
        Ok(e) => e,
        Err(_) => return "v0".into(),
    };

    let data = match env.data {
        Some(d) => d,
        None => return "v0".into(),
    };

    // Only one known version exists so far, and every fallback branch above
    // also returns "v0" — so no test can tell "negotiated v0" apart from
    // "negotiation never ran, defaulted to v0" by inspecting this return
    // value alone until a second entry lands here. See
    // tests/remote_connection.rs for how that's worked around today (asserting
    // the request was made, not what it returned).
    let known = ["v0"];
    for version in known.iter().rev() {
        if data.api.supported.iter().any(|s| s == version) {
            return version.to_string();
        }
    }
    "v0".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_route_is_remembered_for_its_host_until_the_host_is_asked_again() {
        let missing = MissingRoutes::default();
        missing.remember("old", NewRoute::Switch);
        let answers = [
            ("old", NewRoute::Switch),
            ("old", NewRoute::Usage),
            ("local", NewRoute::Switch),
        ]
        .map(|(host, route)| missing.is_missing(host, route));
        assert_eq!(answers, [true, false, false]);
        missing.forget("old");
        assert!(!missing.is_missing("old", NewRoute::Switch));
    }
}
