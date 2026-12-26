use serde_json::json;

use super::native_menu::choose;
use crate::support::app::App;

pub const IN_SETTINGS: &str = "arrow.settings.version.channel";

pub async fn wait_channel(
    app: &mut App,
    picker: &str,
    channel: &str,
) {
    let state = format!("value={channel}");
    let shown = app.matching(json!({"id": picker, "state_contains": state}));
    assert_eq!(shown.await.state, state);
}

pub async fn choose_channel(
    app: &mut App,
    picker: &str,
    offered: &[String],
    channel: &str,
    nth: usize,
) {
    choose(app, offered, channel, nth).await;
    wait_channel(app, picker, channel).await;
}
