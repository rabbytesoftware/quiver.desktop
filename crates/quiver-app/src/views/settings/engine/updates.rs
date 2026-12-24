use gpui::prelude::*;
use gpui::{App, Context, SharedString};
use quiver_state::domain::ArrowChannel;
use quiver_state::i18n::en::{screens, settings as keys};
use quiver_state::settings::{ChannelRow, EngineModel, QuiverPart, UpdateRows};
use quiver_ui::inspect::Kind;
use quiver_ui::{IconName, Select, SelectOption};
use serde_json::{json, Value};

use crate::views::settings::part_updates::{words_of, PartUpdates};
use crate::views::settings::rows::{
    action_button, reported, value_text, SettingRow, SettingSection,
};
use crate::views::settings::SettingsView;

const CHANNEL: &str = "settings.engine.channel";
const CHANNEL_SELECT: &str = "settings.engine.channel-select";
const CHANNEL_RETRY: &str = "settings.engine.channel.retry";
const CORE: &str = "settings.core";
const INSTALLED: &str = "settings.core.installed";
const AVAILABLE: &str = "settings.core.available";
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
    let rows = view.core.read(cx).card(QuiverPart::Core).rows();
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
    let current: Option<SharedString> = row.channel.clone().map(Into::into);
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
    let version = |id: &'static str, label, version: &Option<String>, otherwise| {
        let version = version.clone().unwrap_or_else(|| app.t(otherwise));
        SettingRow::new(id, app.t(label)).child(value_text(format!("{id}.value"), version, cx))
    };
    let updates = PartUpdates {
        id: CORE,
        part: QuiverPart::Core,
        rows,
        core: &view.core,
        translator: app.translator,
    };
    let actions = SettingRow::new(ACTIONS, app.t(screens::SETTINGS_ABOUT_CORE))
        .children(updates.retry_button())
        .child(updates.check_button())
        .children(updates.update_button());
    [
        version(
            INSTALLED,
            keys::ENGINE_SELF_UPDATE_INSTALLED,
            &rows.installed,
            keys::ENGINE_SELF_UPDATE_UNKNOWN,
        ),
        version(
            AVAILABLE,
            keys::ENGINE_SELF_UPDATE_AVAILABLE,
            &rows.available,
            keys::ENGINE_SELF_UPDATE_CURRENT,
        ),
        match words_of(&rows.note, &app.translator) {
            Some(note) => actions.described(note),
            None => actions,
        },
    ]
}
