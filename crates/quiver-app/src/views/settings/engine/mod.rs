mod command_line;
mod logs;
mod ports;
#[cfg(test)]
mod tests;
mod updates;

use gpui::prelude::*;
use gpui::{div, px, App, Context, Div, Window};
use quiver_state::i18n::en::settings as keys;
use quiver_state::i18n::Params;
use quiver_state::settings::EngineModel;
use quiver_ui::IconName;

use super::rows::{action_button, Note, NoteTone};
use super::SettingsView;
use crate::model::AppModel;

const RETRY: &str = "settings.engine.retry";
const NOTES_ABOVE: f32 = -8.0;

pub(super) fn engine(
    view: &SettingsView,
    window: &Window,
    cx: &Context<SettingsView>,
) -> Div {
    let app = view.app.read(cx);
    let host = host_note(app);
    let core = view.core.read(cx);
    let Some(model) = &core.model else {
        return div().children(notes(host)).child(waiting(view, cx));
    };
    let told = host.into_iter().chain(news(app, model));
    div()
        .children(notes(told))
        .child(ports::ports(view, model, window, cx))
        .child(logs::logs(view, model, cx))
        .child(updates::updates(view, model, cx))
        .children(command_line::command_line(view, cx))
}

fn notes(told: impl IntoIterator<Item = Note>) -> Option<Div> {
    let told = told.into_iter().collect::<Vec<_>>();
    if told.is_empty() {
        return None;
    }
    Some(div().mt(px(NOTES_ABOVE)).children(told))
}

fn host_note(app: &AppModel) -> Option<Note> {
    if !app.remote_control.is_on() {
        return None;
    }
    let connections = app.services.connections.snapshot();
    let host = Params::new().with("host", connections.active()?.name.as_str());
    let words = app.translator.t_with(keys::ENGINE_NOTE, &host);
    Some(Note::new(words, NoteTone::Plain))
}

fn news(
    app: &AppModel,
    model: &EngineModel,
) -> impl Iterator<Item = Note> {
    let restart = model.is_restart_required;
    let restart = restart.then(|| Note::new(app.t(keys::ENGINE_RESTART), NoteTone::Plain));
    let corrected = model.corrected.as_ref().map(|settings| {
        let named = Params::new().with("settings", settings.as_str());
        let words = app.translator.t_with(keys::ENGINE_CORRECTED, &named);
        Note::new(words, NoteTone::Plain)
    });
    let failed = model.patch_error.clone();
    let failed = failed.map(|error| Note::new(error, NoteTone::Failure));
    [restart, corrected, failed].into_iter().flatten()
}

pub(super) fn waiting(
    view: &SettingsView,
    cx: &App,
) -> Div {
    let app = view.app.read(cx);
    let Some(error) = view.core.read(cx).engine.error.clone() else {
        let words = app.t(keys::ENGINE_LOADING);
        return div().child(Note::new(words, NoteTone::Plain));
    };
    let core = view.core.clone();
    let label = app.t(keys::ENGINE_RETRY);
    let retry = action_button(
        RETRY,
        IconName::ArrowClockwise,
        label,
        true,
        move |_, cx| {
            core.update(cx, |core, cx| core.load_config(cx));
        },
    );
    div()
        .flex()
        .flex_col()
        .items_start()
        .child(Note::new(error, NoteTone::Failure))
        .child(retry)
}
