//! `AppServices` end to end against a fake local daemon.
#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use quiver_app::services::{AppServices, FileKeyValue};
use quiver_platform::LIBRARY_FILE;
use quiver_state::domain::{ConnectionStatus, LOCAL_CONNECTION_ID};
use quiver_state::library::tree::{LibraryTree, TreeNode};
use serde_json::json;
use support::{accept_everything, FakeDaemon, LocalSetup, Reply, Routes};

const GAME: &str = "github.com/acme/game";

async fn wait_for_status(
    services: &AppServices,
    wanted: ConnectionStatus,
) {
    let mut changes = services.status.store().subscribe();
    while services.status.status() != wanted {
        changes.changed().await.unwrap();
    }
}

#[tokio::test]
async fn the_local_daemon_is_adopted_the_stores_fill_and_shutdown_is_idempotent() {
    let setup = LocalSetup::new();
    let daemon = FakeDaemon::bind(&setup.socket, accept_everything());

    let services = AppServices::build(setup.config()).await;
    wait_for_status(&services, ConnectionStatus::Ready).await;

    let state = services.connections.snapshot();
    assert_eq!(state.active_id, "local");
    assert_eq!(state.connections.len(), 1);

    services.shutdown_async().await;
    services.shutdown_async().await;
    assert!(services.arrow_windows.open_apps().is_empty());

    // The daemon was found running, not started by this app, so quitting leaves it alone.
    assert!(
        tokio::net::UnixStream::connect(&setup.socket).await.is_ok(),
        "an adopted daemon must survive the app"
    );
    drop(daemon);
}

#[tokio::test]
async fn opening_an_arrow_app_without_a_window_to_show_it_in_fails_cleanly() {
    let setup = LocalSetup::new();
    let _daemon = FakeDaemon::bind(&setup.socket, accept_everything());
    let services = AppServices::build(setup.config()).await;

    assert!(services
        .arrow_windows
        .show("github.com/user/chat", "Chat")
        .await
        .is_err());
    assert!(services.arrow_windows.open_apps().is_empty());
    services.shutdown_async().await;
}

fn one_arrow() -> Routes {
    Arc::new(|asked| match asked.path.as_str() {
        "/v0/arrow?user_installed=true" => Reply::Json(
            200,
            json!({"success": true, "data": [{"namespace": GAME, "name": "Game", "versions": [
                {"ref": "stable", "resolved_ref": "v1", "state": "ready"}
            ]}]})
            .to_string(),
        ),
        "/v0/arrow" | "/v0/runtime" | "/v0/download" => Reply::WebSocket(Vec::new()),
        _ => Reply::Json(200, json!({"success": true, "data": null}).to_string()),
    })
}

#[tokio::test]
async fn the_library_of_the_host_is_saved_in_its_own_file() {
    let setup = LocalSetup::new();
    let _daemon = FakeDaemon::bind(&setup.socket, one_arrow());
    let services = AppServices::build(setup.config()).await;
    let mut expected = LibraryTree::empty(LOCAL_CONNECTION_ID);
    expected
        .nodes
        .push(TreeNode::arrow(&format!("{GAME}@stable")));
    let mut changes = services.library.store().subscribe();
    while services.library.store().snapshot() != expected {
        changes.changed().await.unwrap();
    }
    services.shutdown_async().await;
    let saved = FileKeyValue::open(setup.data.path().join(LIBRARY_FILE));
    assert_eq!(LibraryTree::load(&saved, LOCAL_CONNECTION_ID), Ok(expected));
}
