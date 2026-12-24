//! Merging the live active connection with the saved ones into one list.

use crate::types::ConnectionConfig;

pub(super) fn merge_connections(
    active_id: &str,
    active_config: ConnectionConfig,
    local_default: ConnectionConfig,
    remotes: Vec<ConnectionConfig>,
) -> Vec<ConnectionConfig> {
    let local_config = if active_id == "local" {
        active_config.clone()
    } else {
        local_default
    };

    let mut list = vec![local_config];
    let mut active_is_listed = active_id == "local";
    for remote in remotes {
        if remote.id == active_id {
            list.push(ConnectionConfig {
                url: remote.url,
                ..active_config.clone()
            });
            active_is_listed = true;
        } else {
            list.push(remote);
        }
    }
    if !active_is_listed {
        list.push(active_config);
    }
    list
}

#[cfg(test)]
mod tests;
