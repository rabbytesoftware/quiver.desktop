use gpui::prelude::*;
use gpui::{Context, Window};
use quiver_state::i18n::en::settings as keys;
use quiver_state::settings::engine::port_reset_patch;
use quiver_state::settings::{EngineModel, PortField, PortRow, TypedSetting};

use crate::views::settings::rows::{SettingRow, SettingSection};
use crate::views::settings::SettingsView;

fn id_of(field: PortField) -> &'static str {
    match field {
        PortField::Lowest => "settings.engine.port-start",
        PortField::Highest => "settings.engine.port-end",
    }
}

pub(super) fn ports(
    view: &SettingsView,
    model: &EngineModel,
    window: &Window,
    cx: &Context<SettingsView>,
) -> SettingSection {
    let title = view.app.read(cx).t(keys::ENGINE_PORTS_TITLE);
    let rows = model.ports.iter();
    SettingSection::new(title).children(rows.map(|row| port_row(view, row, window, cx)))
}

fn port_row(
    view: &SettingsView,
    row: &PortRow,
    window: &Window,
    cx: &Context<SettingsView>,
) -> SettingRow {
    let app = view.app.read(cx);
    let (id, label) = (id_of(row.field), app.t(row.field.label()));
    let usual = || app.t(row.field.description());
    let description = row.problem.clone().unwrap_or_else(usual);
    let setting = TypedSetting::Port(row.field);
    let field = view.fields.field(setting, id, label.clone(), window, cx);
    let (core, key) = (view.core.clone(), row.field.key());
    SettingRow::new(id, label)
        .described(description)
        .reset(row.can_reset, move |_, cx| {
            core.update(cx, |core, cx| core.patch(port_reset_patch(key), cx));
        })
        .children(field)
}
