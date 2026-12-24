use std::collections::HashMap;
use std::sync::{PoisonError, RwLock};

use sha2::{Digest, Sha256};

const BYTES_IN_A_LABEL: usize = 16;
const BETWEEN: [u8; 1] = [0];

pub fn host_label(
    connection: &str,
    namespace: &str,
) -> String {
    Sha256::new()
        .chain_update(connection)
        .chain_update(BETWEEN)
        .chain_update(namespace)
        .finalize()
        .iter()
        .take(BYTES_IN_A_LABEL)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn arrow_host(
    connection: &str,
    namespace: &str,
) -> String {
    format!("{}.localhost", host_label(connection, namespace))
}

#[derive(Default)]
pub struct ArrowHosts {
    by_host: RwLock<HashMap<String, String>>,
}

impl ArrowHosts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(
        &self,
        connection: &str,
        namespace: &str,
    ) -> String {
        let host = arrow_host(connection, namespace);
        self.by_host
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(host.clone(), namespace.to_string());
        host
    }

    pub fn namespace_for(
        &self,
        host: &str,
    ) -> Option<String> {
        self.by_host
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(host)
            .cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHAT: &str = "github.com/user/chat@v1";

    #[test]
    fn a_label_is_32_lowercase_hex_and_stays_the_same_between_launches() {
        assert_eq!(
            host_label("local", CHAT),
            "437ef95b7069b974b5f3995339a631d7"
        );
    }

    #[test]
    fn the_same_arrow_on_two_hosts_and_two_arrows_on_one_have_different_labels() {
        let label = host_label("local", CHAT);
        assert_ne!(label, host_label("remote-1", CHAT));
        assert_ne!(label, host_label("local", "github.com/user/other"));
        assert_ne!(host_label("a", "bc"), host_label("ab", "c"));
    }

    #[test]
    fn each_registered_host_maps_back_and_an_unknown_one_does_not() {
        let hosts = ArrowHosts::new();
        let registered = ["local", "remote-1"].map(|host| hosts.register(host, CHAT));
        for host in &registered {
            assert_eq!(hosts.namespace_for(host).as_deref(), Some(CHAT));
        }
        assert_eq!(hosts.register("local", CHAT), registered[0]);
        assert_eq!(hosts.namespace_for("deadbeef"), None);
    }

    #[test]
    fn a_registered_host_is_the_label_under_localhost_and_the_bare_label_is_unknown() {
        let hosts = ArrowHosts::new();
        let label = host_label("local", CHAT);
        assert_eq!(hosts.register("local", CHAT), format!("{label}.localhost"));
        assert_eq!(hosts.namespace_for(&label), None);
    }
}
