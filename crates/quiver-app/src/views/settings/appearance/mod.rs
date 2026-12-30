mod theme_editor;

use gpui::prelude::*;
use gpui::{div, px, App, Context, Div};
use quiver_state::i18n::en::appearance as keys;
use quiver_state::i18n::Key;
use quiver_state::shell::SidebarSide;
use quiver_state::theme::ThemeMode;
use quiver_ui::Chip;

use super::rows::{SettingRow, SettingSection};
use super::SettingsView;
use crate::model::{save_theme, AppModel};

const THEME: &str = "settings.theme";
const SIDEBAR: &str = "settings.sidebar";
const CHOICE_GAP: f32 = 6.0;
const EDITOR_ABOVE: f32 = 10.0;
const THEMES: [(ThemeMode, &str, Key); 2] = [
    (ThemeMode::Auto, "settings.theme.auto", keys::AUTO),
    (ThemeMode::Manual, "settings.theme.manual", keys::MANUAL),
];
const SIDES: [(SidebarSide, &str, Key); 2] = [
    (SidebarSide::Left, "settings.side.left", keys::LEFT),
    (SidebarSide::Right, "settings.side.right", keys::RIGHT),
];

pub(super) fn appearance(
    view: &mut SettingsView,
    cx: &mut Context<SettingsView>,
) -> Div {
    let editor =
        theme_editor::shown(view, cx).map(|editor| div().mt(px(EDITOR_ABOVE)).child(editor));
    let app = view.app.read(cx);
    let (mode, side) = (app.theme.choice.mode, app.shell.sidebar_side);
    let theme_row = SettingRow::new(THEME, app.t(keys::COLOR_THEME))
        .child(choices(THEMES, mode, view, set_mode, cx));
    let theme = SettingSection::new(app.t(keys::THEME_TITLE))
        .child(theme_row)
        .children(editor);
    let side_row = SettingRow::new(SIDEBAR, app.t(keys::SIDEBAR_SIDE))
        .described(app.t(keys::SIDEBAR_SIDE_DESCRIPTION))
        .child(choices(SIDES, side, view, AppModel::put_sidebar_on, cx));
    let layout = SettingSection::new(app.t(keys::LAYOUT_TITLE)).child(side_row);
    div().child(theme).child(layout)
}

fn choices<T: Copy + PartialEq + 'static>(
    offered: [(T, &'static str, Key); 2],
    chosen: T,
    view: &SettingsView,
    pick: fn(&mut AppModel, T, &mut Context<AppModel>),
    cx: &App,
) -> Div {
    let chips = offered.map(|(value, id, label)| {
        let app = view.app.clone();
        Chip::new(id, app.read(cx).t(label))
            .selected(value == chosen)
            .on_click(move |_, _, cx| app.update(cx, |app, cx| pick(app, value, cx)))
    });
    div().flex().gap(px(CHOICE_GAP)).children(chips)
}

fn set_mode(
    app: &mut AppModel,
    mode: ThemeMode,
    cx: &mut Context<AppModel>,
) {
    app.theme.choice.mode = mode;
    save_theme(app.services.key_value.as_ref(), &app.theme.choice);
    cx.notify();
}
