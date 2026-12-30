use super::*;
use crate::types::ConnectionKind;

fn config(
    id: &str,
    name: &str,
) -> ConnectionConfig {
    ConnectionConfig {
        id: id.into(),
        name: name.into(),
        kind: ConnectionKind::Remote,
        url: Some(format!("http://{id}.example")),
        api_version: "v0".into(),
    }
}

#[test]
fn merge_connections_lists_local_once_alongside_every_saved_remote() {
    let local = config("local", "Local");
    let remotes = vec![config("home-lab", "Home Lab")];

    let list = merge_connections("local", local.clone(), local.clone(), remotes);

    let ids: Vec<&str> = list.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["local", "home-lab"]);
}

#[test]
fn merge_connections_does_not_duplicate_the_active_remote_or_drop_local() {
    let local_default = config("local", "Local");
    let active_remote = config("home-lab", "Home Lab");
    let remotes = vec![active_remote.clone()];

    let list = merge_connections("home-lab", active_remote, local_default, remotes);

    let ids: Vec<&str> = list.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(
        ids,
        ["local", "home-lab"],
        "must list each connection exactly once"
    );
}

#[test]
fn the_active_remote_has_its_saved_name_and_address_and_the_version_it_speaks() {
    let local_default = config("local", "Local");
    let live = ConnectionConfig {
        api_version: "v1".into(),
        ..config("home-lab", "Home Lab")
    };
    let saved = ConnectionConfig {
        url: Some("https://moved.example".into()),
        ..config("home-lab", "Renamed")
    };
    let wanted = ConnectionConfig {
        api_version: "v1".into(),
        ..saved.clone()
    };

    let list = merge_connections("home-lab", live, local_default.clone(), vec![saved]);

    assert_eq!(list, [local_default, wanted]);
}

#[test]
fn merge_connections_keeps_an_active_connection_that_is_no_longer_saved() {
    let local_default = config("local", "Local");
    let active_remote = config("home-lab", "Home Lab");

    let list = merge_connections("home-lab", active_remote, local_default, vec![]);

    let ids: Vec<&str> = list.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["local", "home-lab"]);
}
