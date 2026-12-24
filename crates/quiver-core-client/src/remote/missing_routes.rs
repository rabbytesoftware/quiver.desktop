use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::new_route::NewRoute;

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
