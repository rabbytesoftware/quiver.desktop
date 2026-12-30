mod connection_config;
mod connection_kind;
mod connections_state;
mod core_status;
mod event_sink;
mod quiver_connection;

pub use connection_config::ConnectionConfig;
pub use connection_kind::ConnectionKind;
pub use connections_state::ConnectionsState;
pub use core_status::CoreStatus;
pub use event_sink::EventSink;
pub use quiver_connection::QuiverConnection;

pub fn should_announce_self(kind: ConnectionKind) -> bool {
    kind == ConnectionKind::Local
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_status_serializes_to_snake_case() {
        let json = serde_json::to_string(&CoreStatus::Disconnected).unwrap();
        assert_eq!(json, r#""disconnected""#);
    }

    #[test]
    fn kind_keeps_its_wire_spelling() {
        assert_eq!(
            serde_json::to_string(&ConnectionKind::Local).unwrap(),
            r#""local""#
        );
        let cfg: ConnectionConfig = serde_json::from_str(
            r#"{"id":"a","name":"A","kind":"remote","url":"http://x","api_version":"v0"}"#,
        )
        .unwrap();
        assert_eq!(cfg.kind, ConnectionKind::Remote);
    }

    #[test]
    fn only_the_local_connection_announces_itself() {
        assert!(should_announce_self(ConnectionKind::Local));
        assert!(!should_announce_self(ConnectionKind::Remote));
    }
}
