mod core_answer;
mod own_parts;

use quiver_state::domain::{ArrowChannel, ChannelKind};
use quiver_state::settings::{ConfigView, PathStatus};
use serde_json::{json, Value};

pub use core_answer::CoreAnswer;
pub use own_parts::{own_rows, read_own};

const FOLDER: &str = "/home/mock/.quiver/bin";
const PROFILE: &str = "/home/mock/.zshrc";

pub fn config() -> ConfigView {
    let config = values();
    ConfigView {
        running: config.clone(),
        configured: config.clone(),
        defaults: config,
        restart_required: Vec::new(),
        corrected: Vec::new(),
    }
}

fn values() -> Value {
    json!({
        "netbridge": {
            "ephemeral_port_start": 7000,
            "ephemeral_port_end": 7999,
            "enabled": true,
        },
        "logger": {"enabled": true, "level": "info"},
        "arrows": {
            "self_update_channel": "nightly",
            "version_check_interval": "6h",
        },
        "manifold": {"fetch_timeout": "30s", "fletcher": {"enabled": true}},
        "search": {
            "per_provider_limit": 25,
            "provider_timeout": "10s",
            "unmarked": {"min_stars": 50},
        },
        "recommendation": {"enabled": true, "refresh_interval": "6h"},
    })
}

pub fn channels() -> Vec<ArrowChannel> {
    ["stable", "nightly"]
        .map(|name| ArrowChannel {
            name: name.into(),
            kind: ChannelKind::Pointer,
            latest: name.into(),
            count: None,
            members: None,
        })
        .into()
}

pub fn path() -> PathStatus {
    PathStatus {
        bin_dir: FOLDER.into(),
        on_path: false,
        configured: false,
        files: vec![PROFILE.into()],
    }
}
