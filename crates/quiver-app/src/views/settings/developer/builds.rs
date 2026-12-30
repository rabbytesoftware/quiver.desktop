use gpui::prelude::*;
use gpui::Context;
use quiver_state::i18n::en::settings as keys;
use quiver_ui::IconName;

use crate::model::{build_indicator, AppModel};
use crate::views::settings::rows::{action_button, switch, SettingRow, SettingSection};
use crate::views::settings::SettingsView;

const INDICATOR: &str = "settings.indicator";
const CONSOLE: &str = "settings.console";
const OPEN_CONSOLE: &str = "settings.console.open";
const OWN_ARROWS: &str = "settings.own-components";

pub(super) fn builds(
    view: &SettingsView,
    cx: &Context<SettingsView>,
) -> SettingSection {
    let title = view.app.read(cx).t(keys::GENERAL_BUILD_TITLE);
    SettingSection::new(title)
        .child(indicator_row(view, cx))
        .child(console_row(view, cx))
}

fn indicator_row(
    view: &SettingsView,
    cx: &Context<SettingsView>,
) -> SettingRow {
    let app = view.app.read(cx);
    let indicator = build_indicator(app);
    let label = app.t(keys::GENERAL_BUILD_INDICATOR);
    let (change, reset) = (view.app.clone(), view.app.clone());
    let control = switch(
        INDICATOR,
        label.clone(),
        indicator.shown(),
        move |is_on, cx| {
            change.update(cx, |app, cx| app.show_builds(is_on, cx));
        },
    );
    SettingRow::new(INDICATOR, label)
        .described(app.t(keys::GENERAL_BUILD_INDICATOR_DESCRIPTION))
        .reset(indicator.changed(), move |_, cx| {
            reset.update(cx, AppModel::reset_builds);
        })
        .child(control)
}

fn console_row(
    view: &SettingsView,
    cx: &Context<SettingsView>,
) -> SettingRow {
    let app = view.app.read(cx);
    let model = view.app.clone();
    let label = app.t(keys::GENERAL_BUILD_OPEN_CONSOLE);
    let icon = IconName::TerminalWindow;
    let open = action_button(OPEN_CONSOLE, icon, label, true, move |_, cx| {
        model.update(cx, AppModel::toggle_console);
    });
    SettingRow::new(CONSOLE, app.t(keys::GENERAL_BUILD_CONSOLE))
        .described(app.t(keys::GENERAL_BUILD_CONSOLE_DESCRIPTION))
        .child(open)
}

pub(super) fn own_arrows(
    view: &SettingsView,
    cx: &Context<SettingsView>,
) -> SettingSection {
    let app = view.app.read(cx);
    let is_shown = app.show_self_components;
    let label = app.t(keys::GENERAL_LIBRARY_LABEL);
    let (change, reset) = (view.app.clone(), view.app.clone());
    let control = switch(OWN_ARROWS, label.clone(), is_shown, move |is_on, cx| {
        change.update(cx, |app, cx| app.show_own_arrows(is_on, cx));
    });
    let row = SettingRow::new(OWN_ARROWS, label)
        .described(app.t(keys::GENERAL_LIBRARY_DESCRIPTION))
        .reset(!is_shown, move |_, cx| {
            reset.update(cx, |app, cx| app.show_own_arrows(true, cx));
        })
        .child(control);
    SettingSection::new(app.t(keys::GENERAL_LIBRARY_TITLE)).child(row)
}
