mod connection_config;
mod connection_kind;
mod connection_status;

pub use connection_config::ConnectionConfig;
pub use connection_kind::ConnectionKind;
pub use connection_status::ConnectionStatus;

pub const LOCAL_CONNECTION_ID: &str = "local";

pub fn local_connection() -> ConnectionConfig {
    ConnectionConfig {
        id: LOCAL_CONNECTION_ID.into(),
        name: "Local".into(),
        kind: ConnectionKind::Local,
        url: None,
        api_version: "v0".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_connection_has_correct_id_and_kind() {
        let c = local_connection();
        assert_eq!(c.id, LOCAL_CONNECTION_ID);
        assert_eq!(c.kind, ConnectionKind::Local);
        assert!(c.url.is_none());
        assert_eq!(c.api_version, "v0");
    }
}
