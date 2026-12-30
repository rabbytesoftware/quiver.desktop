use std::collections::HashSet;
use std::sync::{Mutex, MutexGuard, PoisonError};

use url::Url;

use crate::transport::http::web_address;

type Server = (String, u16);

#[derive(Debug, Default)]
pub struct HttpsOnly(Mutex<HashSet<Server>>);

impl HttpsOnly {
    pub(crate) fn learn(
        &self,
        address: &str,
    ) {
        if let Some(server) = server_of(address) {
            self.servers().insert(server);
        }
    }

    pub(crate) fn holds(
        &self,
        address: &str,
    ) -> bool {
        server_of(address).is_some_and(|server| self.servers().contains(&server))
    }

    fn servers(&self) -> MutexGuard<'_, HashSet<Server>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn server_of(address: &str) -> Option<Server> {
    let place = Url::parse(&web_address(address)).ok()?;
    Some((place.host_str()?.to_owned(), place.port_or_known_default()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_learnt_counts_for_every_address_of_that_server() {
        let known = HttpsOnly::default();
        known.learn("http://lab.example/home");
        for (address, wanted) in [
            ("http://lab.example/home", true),
            ("tcp://LAB.example:80/", true),
            ("http://lab.example/other", true),
            ("http://lab.example:8080", false),
            ("http://lab.example.org", false),
            ("not an address", false),
        ] {
            assert_eq!(known.holds(address), wanted, "{address}");
        }
    }
}
