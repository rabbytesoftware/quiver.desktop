use gpui::prelude::*;
use gpui::{Context, SharedString};
use quiver_state::i18n::en::settings as keys;
use quiver_state::i18n::Key;
use quiver_state::settings::{normalise_level, EngineModel, Level};
use quiver_ui::inspect::Kind;
use quiver_ui::{Select, SelectOption};
use serde_json::{json, Value};

use crate::model::AppModel;
use crate::views::settings::rows::{reported, switch, SettingRow, SettingSection};
use crate::views::settings::SettingsView;

const DISK: &str = "settings.engine.logs-disk";
const LEVEL: &str = "settings.engine.logs-level";
const LEVELS: [(Level, Key); 4] = [
    (Level::Debug, keys::ENGINE_LOGS_LEVEL_DEBUG),
    (Level::Info, keys::ENGINE_LOGS_LEVEL_INFO),
    (Level::Warn, keys::ENGINE_LOGS_LEVEL_WARN),
    (Level::Error, keys::ENGINE_LOGS_LEVEL_ERROR),
];

fn on_disk(value: Value) -> Value {
    json!({"logger": {"enabled": value}})
}

fn at_level(value: Value) -> Value {
    json!({"logger": {"level": value}})
}

pub(super) fn logs(
    view: &SettingsView,
    model: &EngineModel,
    cx: &Context<SettingsView>,
) -> SettingSection {
    let title = view.app.read(cx).t(keys::ENGINE_LOGS_TITLE);
    SettingSection::new(title)
        .child(disk_row(view, model, cx))
        .child(level_row(view, model, cx))
}

fn disk_row(
    view: &SettingsView,
    model: &EngineModel,
    cx: &Context<SettingsView>,
) -> SettingRow {
    let app = view.app.read(cx);
    let label = app.t(keys::ENGINE_LOGS_DISK);
    let (core, reset) = (view.core.clone(), view.core.clone());
    let control = switch(
        DISK,
        label.clone(),
        model.logs.is_on_disk,
        move |is_on, cx| {
            core.update(cx, |core, cx| core.patch(on_disk(is_on.into()), cx));
        },
    );
    SettingRow::new(DISK, label)
        .described(app.t(keys::ENGINE_LOGS_DISK_DESCRIPTION))
        .reset(model.logs.can_reset_disk, move |_, cx| {
            reset.update(cx, |core, cx| core.patch(on_disk(Value::Null), cx));
        })
        .child(control)
}

fn level_row(
    view: &SettingsView,
    model: &EngineModel,
    cx: &Context<SettingsView>,
) -> SettingRow {
    let app = view.app.read(cx);
    let label = app.t(keys::ENGINE_LOGS_LEVEL);
    let level: SharedString = model.logs.level.as_str().into();
    let (core, reset) = (view.core.clone(), view.core.clone());
    let select = Select::new(LEVEL)
        .options(levels(app))
        .value(Some(level.clone()))
        .invalid(model.logs.level_problem.is_some())
        .on_change(move |value, _, cx| {
            let level = normalise_level(&value).as_str();
            core.update(cx, |core, cx| core.patch(at_level(level.into()), cx));
        });
    let state = format!("value={level}");
    let select = reported(select, LEVEL, Kind::Select, label.clone(), state);
    let usual = || app.t(keys::ENGINE_LOGS_LEVEL_DESCRIPTION);
    let description = model.logs.level_problem.clone().unwrap_or_else(usual);
    SettingRow::new(LEVEL, label)
        .described(description)
        .reset(model.logs.can_reset_level, move |_, cx| {
            reset.update(cx, |core, cx| core.patch(at_level(Value::Null), cx));
        })
        .child(select)
}

fn levels(app: &AppModel) -> Vec<SelectOption> {
    LEVELS
        .map(|(level, label)| SelectOption::new(level.as_str(), app.t(label)))
        .into()
}
