use std::collections::BTreeMap;

use quiver_state::dto::download::DownloadMoveRequestDto;
use quiver_state::dto::search::DiscoverRequestDto;
use quiver_state::dto::switch_request::SwitchRequestDto;
use serde_json::json;

use super::example::{assert_reads, Check};

pub const CHECKS: &[Check] = &[
    ("download_move_request.json", |example| {
        assert_reads(example, json!(DownloadMoveRequestDto { position: 2 }));
    }),
    ("switch_request.json", |example| {
        assert_reads(example, json!(switch_to_nightly()));
    }),
    ("discover_request.json", |example| {
        assert_reads(example, json!(jira_in_crowbar()));
    }),
];

fn switch_to_nightly() -> SwitchRequestDto {
    SwitchRequestDto {
        selector: "nightly".into(),
        variables: BTreeMap::new(),
    }
}

fn jira_in_crowbar() -> DiscoverRequestDto {
    DiscoverRequestDto {
        q: "jira".into(),
        extends: Some("github.com/char2cs/crowbar".into()),
        extension_type: Some("extension".into()),
    }
}
