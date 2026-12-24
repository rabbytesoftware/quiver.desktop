use crate::support::app::App;

const SEPARATOR: &str = "-";

pub async fn opened(
    app: &mut App,
    nth: usize,
) -> Vec<String> {
    app.signal(&format!("menu.native.open.{nth}")).await;
    let state = app.bridge.state().await.expect("state.dump");
    let menu = &state["nativeMenu"];
    assert_eq!(menu["shown"], nth, "{menu}");
    assert_eq!(menu["open"], true, "{menu}");
    let items = menu["items"].as_array().expect("items").iter();
    items
        .map(|item| item.as_str().unwrap_or_default().to_owned())
        .collect()
}

pub async fn choose(
    app: &mut App,
    items: &[String],
    label: &str,
    nth: usize,
) {
    let mut choices = items.iter().filter(|item| *item != SEPARATOR);
    let position = choices
        .position(|item| item == label)
        .unwrap_or_else(|| panic!("{label} is not in the menu: {items:?}"));
    let keys = format!("{} Return", vec!["Down"; position + 1].join(" "));
    if let Err(e) = app.bridge.os_key(&keys).await {
        app.fail(&format!("choose {label}: {e}")).await;
    }
    app.signal(&format!("menu.native.closed.{nth}")).await;
}
