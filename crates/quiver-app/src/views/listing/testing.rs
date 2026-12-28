use gpui::{Entity, TestAppContext};
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_state::domain::{local_connection, ConnectionConfig, Home, HomeShelf, SearchEntry};
use serde_json::json;

use crate::model::AppModel;

const PLATFORM: &str = "/v0/system/platform";
pub const LINUX: &str = "linux/amd64";
pub const MAC: &str = "darwin/arm64";

pub async fn go_to(
    app: &Entity<AppModel>,
    core: &FakeCoreApi,
    host: &str,
    platform: &str,
    cx: &mut TestAppContext,
) {
    let known = app.read_with(cx, |app, _| app.services.host.clone());
    core.set_active_host(host);
    core.route(Method::Get, PLATFORM, json!({ "platform": platform }));
    let connection = ConnectionConfig {
        id: host.into(),
        ..local_connection()
    };
    known.enter(host);
    known.read_platform(&connection, platform).await;
    cx.run_until_parked();
}

pub fn made_for(
    name: &str,
    platforms: &[&str],
) -> SearchEntry {
    SearchEntry {
        namespace: format!("github.com/acme/{name}"),
        name: name.into(),
        compatible_os: platforms.iter().map(|name| (*name).into()).collect(),
        ..SearchEntry::default()
    }
}

pub fn recommend(
    app: &Entity<AppModel>,
    arrows: &[SearchEntry],
    cx: &mut TestAppContext,
) {
    let shelf = HomeShelf {
        id: "popular".into(),
        title: "Popular".into(),
        refreshed_at: Some("2026-12-25T00:00:00Z".into()),
        arrows: arrows.to_vec(),
    };
    let home = Home {
        shelves: vec![shelf],
        refreshing: false,
    };
    app.read_with(cx, |app, _| {
        app.home.store().update(|read| read.data = Some(home));
    });
    cx.run_until_parked();
}
