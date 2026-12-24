use gpui::prelude::*;
use gpui::{App, Context};
use quiver_state::domain::ConnectionStatus;
use quiver_state::i18n::en::settings as keys;
use quiver_ui::inspect::Kind;
use quiver_ui::{Select, SelectOption};

use crate::demo::{apply_scenario, Scenario};
use crate::views::settings::rows::{reported, switch, SettingRow, SettingSection};
use crate::views::settings::SettingsView;

const SCENARIO: &str = "settings.mock.scenario";
const UNREACHABLE: &str = "settings.mock.unreachable";

pub(super) fn demo(
    view: &SettingsView,
    cx: &Context<SettingsView>,
) -> Option<SettingSection> {
    let app = view.app.read(cx);
    if !app.demo {
        return None;
    }
    let section = SettingSection::new(app.t(keys::DEVELOPER_MOCK_TITLE))
        .child(scenario_row(view, cx))
        .child(unreachable_row(view, cx));
    Some(section)
}

fn scenario_row(
    view: &SettingsView,
    cx: &App,
) -> SettingRow {
    let app = view.app.read(cx);
    let shown = cx.try_global::<Scenario>().copied().unwrap_or_default();
    let label = app.t(keys::DEVELOPER_MOCK_SCENARIO);
    let options = Scenario::ALL
        .map(|scenario| SelectOption::new(scenario.name(), app.t(scenario.label())))
        .into();
    let model = view.app.clone();
    let select = Select::new(SCENARIO)
        .options(options)
        .value(Some(shown.name().into()))
        .on_change(move |name, _, cx| {
            let Some(scenario) = Scenario::named(&name) else {
                return;
            };
            cx.set_global(scenario);
            apply_scenario(model.read(cx), scenario);
        });
    let state = format!("value={}", shown.name());
    let select = reported(select, SCENARIO, Kind::Select, label.clone(), state);
    SettingRow::new(SCENARIO, label).child(select)
}

fn unreachable_row(
    view: &SettingsView,
    cx: &App,
) -> SettingRow {
    let app = view.app.read(cx);
    let label = app.t(keys::DEVELOPER_CHAOS_UNREACHABLE);
    let is_away = app.services.status.status() == ConnectionStatus::Disconnected;
    let services = app.services.clone();
    let control = switch(UNREACHABLE, label.clone(), is_away, move |is_on, _| {
        services.status.set_status(match is_on {
            true => ConnectionStatus::Disconnected,
            false => ConnectionStatus::Ready,
        });
    });
    SettingRow::new(UNREACHABLE, label).child(control)
}
