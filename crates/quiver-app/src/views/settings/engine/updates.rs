use gpui::prelude::*;
use gpui::{App, Context, SharedString};
use quiver_state::domain::ArrowChannel;
use quiver_state::i18n::en::{screens, settings as keys};
use quiver_state::settings::{AvailableVersion, ChannelRow, EngineModel, QuiverPart, UpdateRows};
use quiver_ui::inspect::Kind;
use quiver_ui::{IconName, Select, SelectOption};
use serde_json::{json, Value};

use crate::views::settings::part_updates::{PartUpdates, UpdateIds};
use crate::views::settings::rows::{
    action_button, reported, value_text, SettingRow, SettingSection,
};
use crate::views::settings::SettingsView;

const CHANNEL: &str = "settings.engine.channel";
const CHANNEL_SELECT: &str = "settings.engine.channel-select";
const CHANNEL_RETRY: &str = "settings.engine.channel.retry";
const CHECK: &str = "settings.core.check";
const UPDATE_IDS: UpdateIds = UpdateIds {
    retry: "settings.core.retry",
    update: "settings.core.update",
};
const ACTIONS: &str = "settings.core.actions";

fn tracking(channel: Value) -> Value {
    json!({"arrows": {"self_update_channel": channel}})
}

pub(super) fn updates(
    view: &SettingsView,
    model: &EngineModel,
    cx: &Context<SettingsView>,
) -> SettingSection {
    let title = view.app.read(cx).t(keys::ENGINE_SELF_UPDATE_TITLE);
    let rows = view.core.read(cx).updates.card(QuiverPart::Core).rows();
    SettingSection::new(title)
        .child(channel_row(view, &model.channel, cx))
        .children(rows.iter().flat_map(|rows| core_rows(view, rows, cx)))
}

fn channel_row(
    view: &SettingsView,
    row: &ChannelRow,
    cx: &Context<SettingsView>,
) -> SettingRow {
    let app = view.app.read(cx);
    let blank = SettingRow::new(CHANNEL, app.t(keys::ENGINE_SELF_UPDATE_CHANNEL));
    let core = view.core.clone();
    match &view.core.read(cx).channels {
        None => blank.described(app.t(keys::ENGINE_SELF_UPDATE_LOADING)),
        Some(Err(_)) => {
            let label = app.t(keys::ENGINE_CHANNEL_RETRY);
            let icon = IconName::ArrowClockwise;
            let retry = action_button(CHANNEL_RETRY, icon, label, true, move |_, cx| {
                core.update(cx, |core, cx| core.load_channels(cx));
            });
            blank
                .described(app.t(keys::ENGINE_SELF_UPDATE_UNAVAILABLE))
                .child(retry)
        }
        Some(Ok(channels)) => {
            let usual = || app.t(keys::ENGINE_SELF_UPDATE_CHANNEL_DESCRIPTION);
            let description = row.problem.clone().unwrap_or_else(usual);
            blank
                .described(description)
                .reset(row.can_reset, move |_, cx| {
                    core.update(cx, |core, cx| core.patch(tracking(Value::Null), cx));
                })
                .child(channel_select(view, row, channels, cx))
        }
    }
}

fn channel_select(
    view: &SettingsView,
    row: &ChannelRow,
    channels: &[ArrowChannel],
    cx: &App,
) -> impl IntoElement {
    let app = view.app.read(cx);
    let core = view.core.clone();
    let options = channels
        .iter()
        .map(|channel| SelectOption::new(channel.name.clone(), channel.name.clone()))
        .collect();
    let shown = &core.read(cx).updates.card(QuiverPart::Core).entry;
    let current: Option<SharedString> = row.followed(shown.as_ref(), channels).map(Into::into);
    let state = format!("value={}", current.clone().unwrap_or_default());
    let select = Select::new(CHANNEL_SELECT)
        .options(options)
        .value(current)
        .placeholder(app.t(keys::ENGINE_SELF_UPDATE_UNSET))
        .invalid(row.problem.is_some())
        .on_change(move |channel, _, cx| {
            let channel = Value::from(channel.as_ref());
            core.update(cx, |core, cx| core.patch(tracking(channel), cx));
        });
    let label = app.t(keys::ENGINE_SELF_UPDATE_CHANNEL);
    reported(select, CHANNEL_SELECT, Kind::Select, label, state)
}

fn core_rows(
    view: &SettingsView,
    rows: &UpdateRows,
    cx: &App,
) -> [SettingRow; 3] {
    let app = view.app.read(cx);
    let unknown = || app.t(keys::ENGINE_SELF_UPDATE_UNKNOWN);
    let available = match &rows.available {
        AvailableVersion::Unknown => unknown(),
        AvailableVersion::UpToDate => app.t(keys::ENGINE_SELF_UPDATE_CURRENT),
        AvailableVersion::Ahead(version) => version.clone(),
    };
    let version = |name, label, version| {
        let value = value_text(format!("settings.core.{name}.value"), version, cx);
        SettingRow::new(format!("settings.core.{name}"), app.t(label)).child(value)
    };
    let updates = PartUpdates {
        ids: UPDATE_IDS,
        part: QuiverPart::Core,
        rows,
        core: &view.core,
        translator: app.translator,
    };
    let actions = SettingRow::new(ACTIONS, app.t(screens::SETTINGS_ABOUT_CORE))
        .children(updates.retry_button())
        .child(updates.check_button(CHECK))
        .children(updates.update_button());
    let installed = rows.installed.clone().unwrap_or_else(unknown);
    [
        version("installed", keys::ENGINE_SELF_UPDATE_INSTALLED, installed),
        version("available", keys::ENGINE_SELF_UPDATE_AVAILABLE, available),
        match &rows.problem {
            Some(problem) => actions.described(problem.clone()),
            None => actions,
        },
    ]
}
