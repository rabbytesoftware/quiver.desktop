use serde_json::Value;

use super::app::App;
use super::events::wait::{within, SHORT};
use super::screen::{until_shown, window_titled, Rect, TitledWindow};

pub const ARROW_CSP: &str = "default-src 'self'; script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; \
style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self'; \
frame-src 'none'; form-action 'self'; base-uri 'self'";

const MAIN: &str = "Quiver";
const HEADER: i32 = 46;
const OFF_BY: i32 = 2;

fn bare(identity: &str) -> String {
    identity.split('@').next().unwrap_or(identity).to_owned()
}

fn is_near(
    seen: i32,
    expected: i32,
) -> bool {
    (seen - expected).abs() <= OFF_BY
}

fn is_under_the_header(
    page: &Rect,
    window: &Rect,
) -> bool {
    is_near(page.x, window.x)
        && is_near(page.y, window.y + HEADER)
        && is_near(page.width, window.width)
        && is_near(page.height, window.height - HEADER)
}

fn windows_in(state: &Value) -> Value {
    let mut windows = state["arrowWindows"].clone();
    for arrow in windows["open"].as_array_mut().into_iter().flatten() {
        *arrow = bare(arrow.as_str().unwrap_or_default()).into();
    }
    for exchange in windows["protocol"].as_array_mut().into_iter().flatten() {
        let arrow = bare(exchange["namespace"].as_str().unwrap_or_default());
        exchange["namespace"] = arrow.into();
    }
    windows
}

pub async fn dump(app: &mut App) -> Value {
    windows_in(&app.bridge.state().await.expect("state.dump"))
}

pub async fn open_apps(app: &mut App) -> Vec<String> {
    let dump = dump(app).await;
    let open = dump["open"].as_array().into_iter().flatten();
    let mut open: Vec<String> = open
        .filter_map(|arrow| arrow.as_str().map(String::from))
        .collect();
    open.sort();
    open
}

pub async fn until(
    app: &mut App,
    what: &str,
    holds: impl Fn(&Value) -> bool,
) -> Value {
    let state = app.until_state(what, |state| holds(&windows_in(state)));
    windows_in(&state.await)
}

pub async fn wait_open(
    app: &mut App,
    expected: &[&str],
) {
    let mut expected: Vec<&str> = expected.to_vec();
    expected.sort_unstable();
    until(app, &format!("open: {expected:?}"), |dump| {
        let open = dump["open"].as_array().into_iter().flatten();
        let mut open: Vec<&str> = open.filter_map(Value::as_str).collect();
        open.sort_unstable();
        open == expected
    })
    .await;
}

fn is_of(
    exchange: &Value,
    namespace: &str,
) -> bool {
    exchange["namespace"] == namespace
}

pub async fn requests(
    app: &mut App,
    namespace: &str,
) -> Vec<Value> {
    let dump = dump(app).await;
    let exchanges = dump["protocol"].as_array().into_iter().flatten();
    exchanges
        .filter(|exchange| is_of(exchange, namespace))
        .cloned()
        .collect()
}

pub async fn wait_served(
    app: &mut App,
    namespace: &str,
) {
    until(app, &format!("a page for {namespace}"), |dump| {
        let mut exchanges = dump["protocol"].as_array().into_iter().flatten();
        exchanges.any(|exchange| is_of(exchange, namespace) && exchange["status"] == 200)
    })
    .await;
}

fn is_one_with_its_page(windows: &[TitledWindow]) -> bool {
    let [window] = windows else {
        return false;
    };
    match window.pages.as_slice() {
        [page] => is_under_the_header(page, &window.rect),
        _ => false,
    }
}

pub async fn wait_window(title: &str) {
    let what = format!("one window titled {title:?} with its page under the header");
    within(&what, SHORT, until_shown(title, is_one_with_its_page)).await;
}

pub async fn wait_no_window(title: &str) {
    let what = format!("no window titled {title:?}");
    within(&what, SHORT, until_shown(title, <[_]>::is_empty)).await;
}

pub fn assert_main_window_has_no_page() {
    let main = window_titled(MAIN);
    assert_eq!(main.pages, [], "a page lies inside the main window");
}

pub async fn wait_at_rest(
    app: &mut App,
    identity: &str,
) {
    let what = format!("Quiver to know that {identity} doesn't run");
    app.until_state(&what, |state| state["arrowStates"][identity] == "ready")
        .await;
    wait_open(app, &[]).await;
}
