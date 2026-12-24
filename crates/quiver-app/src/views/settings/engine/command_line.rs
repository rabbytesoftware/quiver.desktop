use gpui::prelude::*;
use gpui::Context;
use quiver_state::i18n::en::settings as keys;
use quiver_state::i18n::Params;
use quiver_state::settings::{path_state, PathState, PathStatus};
use quiver_ui::IconName;

use crate::model::AppModel;
use crate::views::settings::rows::{action_button, value_text, SettingRow, SettingSection};
use crate::views::settings::SettingsView;

const PATH: &str = "settings.engine.path";
const SET_UP: &str = "settings.engine.path.setup";
const BETWEEN: &str = " · ";
const STATE: &str = "settings.engine.path.state";

pub(super) fn command_line(
    view: &SettingsView,
    cx: &Context<SettingsView>,
) -> Option<SettingSection> {
    let app = view.app.read(cx);
    let path = &view.core.read(cx).path;
    if path.unavailable {
        return None;
    }
    let blank = SettingRow::new(PATH, app.t(keys::ENGINE_PATH_LABEL));
    let row = match &path.status {
        Some(status) => path_row(view, blank, status, cx),
        None => {
            let loading = || app.t(keys::ENGINE_PATH_LOADING);
            blank.described(path.error.clone().unwrap_or_else(loading))
        }
    };
    let title = app.t(keys::ENGINE_PATH_TITLE);
    Some(SettingSection::new(title).child(row))
}

fn path_row(
    view: &SettingsView,
    blank: SettingRow,
    status: &PathStatus,
    cx: &Context<SettingsView>,
) -> SettingRow {
    let app = view.app.read(cx);
    let path = &view.core.read(cx).path;
    let state = path_state(status);
    let words = [
        Some(told(app, state, status)),
        files(app, status),
        path.setup_error.clone(),
    ];
    let words = words.into_iter().flatten().collect::<Vec<_>>();
    let row = blank.described(words.join(BETWEEN));
    let label = match state {
        PathState::Setup => {
            let core = view.core.clone();
            let label = app.t(keys::ENGINE_PATH_SETUP);
            let icon = IconName::TerminalWindow;
            let button = action_button(SET_UP, icon, label, !path.setting_up, move |_, cx| {
                core.update(cx, |core, cx| core.set_up_path(cx));
            });
            return row.child(button);
        }
        PathState::Restart => keys::ENGINE_PATH_STATE_RESTART,
        PathState::Ready => keys::ENGINE_PATH_STATE_READY,
    };
    row.child(value_text(STATE, app.t(label), cx))
}

fn told(
    app: &AppModel,
    state: PathState,
    status: &PathStatus,
) -> String {
    let folder = Params::new().with("dir", status.bin_dir.as_str());
    let words = match state {
        PathState::Setup => keys::ENGINE_PATH_DESCRIPTION_SETUP,
        PathState::Restart => keys::ENGINE_PATH_DESCRIPTION_RESTART,
        PathState::Ready => keys::ENGINE_PATH_DESCRIPTION_READY,
    };
    app.translator.t_with(words, &folder)
}

fn files(
    app: &AppModel,
    status: &PathStatus,
) -> Option<String> {
    if status.files.is_empty() {
        return None;
    }
    let files = Params::new().with("files", status.files.join(", "));
    Some(app.translator.t_with(keys::ENGINE_PATH_FILES, &files))
}
