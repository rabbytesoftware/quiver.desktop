mod keyring_store;
mod memory_secret_store;
mod secret_store;

pub use keyring_store::KeyringStore;
pub use memory_secret_store::MemorySecretStore;
pub use secret_store::SecretStore;

pub const KEYRING_SERVICE: &str = "quiver.desktop";

pub fn arrow_secret_account(
    host: &str,
    arrow: &str,
    variable: &str,
) -> String {
    format!("arrow:{host}:{arrow}:{variable}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_service_name_is_the_one_existing_secrets_live_under() {
        assert_eq!(KEYRING_SERVICE, "quiver.desktop");
    }

    #[test]
    fn an_arrows_secret_is_named_apart_from_the_hosts_own() {
        assert_eq!(
            arrow_secret_account("local", "github.com/acme/game@stable", "TOKEN"),
            "arrow:local:github.com/acme/game@stable:TOKEN"
        );
    }

    #[test]
    fn the_memory_store_sets_gets_and_deletes() {
        let store = MemorySecretStore::new();
        assert_eq!(store.get("c1").unwrap(), None);
        store.set("c1", "tok").unwrap();
        assert_eq!(store.get("c1").unwrap().as_deref(), Some("tok"));
        store.set("c1", "tok2").unwrap();
        assert_eq!(store.get("c1").unwrap().as_deref(), Some("tok2"));
        store.delete("c1").unwrap();
        store.delete("c1").unwrap();
        assert_eq!(store.get("c1").unwrap(), None);
    }

    #[test]
    fn the_store_is_usable_as_a_trait_object() {
        let store: Box<dyn SecretStore> = Box::new(MemorySecretStore::new());
        store.set("a", "b").unwrap();
        assert_eq!(store.get("a").unwrap().as_deref(), Some("b"));
    }
}
