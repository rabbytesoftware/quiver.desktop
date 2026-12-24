use gpui::prelude::*;
use gpui::{AnyElement, Context, Window};
use quiver_state::i18n::en::settings as keys;
use quiver_state::i18n::Key;
use quiver_state::settings::core_options::{option_patch, CoreOptionRow, OptionValue};
use quiver_state::settings::TypedSetting;
use serde_json::Value;

use crate::model::AppModel;
use crate::views::settings::rows::{switch, SettingRow, SettingSection};
use crate::views::settings::SettingsView;

pub(super) fn options(
    view: &SettingsView,
    sections: &[(Key, Vec<CoreOptionRow>)],
    window: &Window,
    cx: &Context<SettingsView>,
) -> Vec<SettingSection> {
    let section = |(title, rows): &(Key, Vec<CoreOptionRow>)| {
        let rows = rows.iter().map(|row| option_row(view, row, window, cx));
        SettingSection::new(view.app.read(cx).t(*title)).children(rows)
    };
    sections.iter().map(section).collect()
}

fn option_row(
    view: &SettingsView,
    row: &CoreOptionRow,
    window: &Window,
    cx: &Context<SettingsView>,
) -> SettingRow {
    let app = view.app.read(cx);
    let id = format!("settings.config.{}", row.option.id);
    let (core, path) = (view.core.clone(), row.option.path);
    let control = control(view, row, id.clone(), window, cx);
    SettingRow::new(id, app.t(row.option.label))
        .described(described(app, row))
        .reset(row.can_reset, move |_, cx| {
            core.update(cx, |core, cx| {
                core.patch(option_patch(path, Value::Null), cx)
            });
        })
        .children(control)
}

fn described(
    app: &AppModel,
    row: &CoreOptionRow,
) -> String {
    if let Some(problem) = &row.problem {
        return problem.clone();
    }
    app.t(match row.pending_restart {
        true => keys::CORE_PENDING_RESTART,
        false => row.option.description,
    })
}

fn control(
    view: &SettingsView,
    row: &CoreOptionRow,
    id: String,
    window: &Window,
    cx: &Context<SettingsView>,
) -> Option<AnyElement> {
    let label = view.app.read(cx).t(row.option.label);
    let OptionValue::Toggle(is_on) = row.value else {
        let setting = TypedSetting::Core(row.option);
        let field = view.fields.field(setting, id, label, window, cx);
        return field.map(IntoElement::into_any_element);
    };
    let (core, path) = (view.core.clone(), row.option.path);
    let control = switch(id, label, is_on, move |is_on, cx| {
        core.update(cx, |core, cx| {
            core.patch(option_patch(path, is_on.into()), cx)
        });
    });
    Some(control.into_any_element())
}
