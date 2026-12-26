use quiver_state::persistence::KeyValueStore;
use quiver_state::shell::{ShellSettings, WindowTheme, SHELL_STORAGE_KEY};
use quiver_state::theme::ThemeChoice;
use serde_json::{json, Value};

pub fn load(store: &dyn KeyValueStore) -> (ShellSettings, WindowTheme) {
    let shell: Value = store
        .get(SHELL_STORAGE_KEY)
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or(Value::Null);
    let settings = ShellSettings::from_stored(
        shell.get("sidebarSide").and_then(Value::as_str),
        shell.get("sidebarWidth").and_then(Value::as_f64),
        shell.get("sidebarHidden").and_then(Value::as_bool),
    );
    (settings, WindowTheme::new(ThemeChoice::load(store)))
}

pub fn save_shell(
    store: &dyn KeyValueStore,
    settings: &ShellSettings,
) {
    let value = json!({
        "sidebarSide": settings.sidebar_side.as_stored(),
        "sidebarWidth": settings.sidebar_width,
        "sidebarHidden": !settings.sidebar.is_docked(),
    });
    if let Err(err) = store.set(SHELL_STORAGE_KEY, &value.to_string()) {
        log::warn!("could not save the shell settings: {err}");
    }
}

pub fn save_theme(
    store: &dyn KeyValueStore,
    theme: &ThemeChoice,
) {
    if let Err(err) = theme.save(store) {
        log::warn!("could not save the theme: {err}");
    }
}
