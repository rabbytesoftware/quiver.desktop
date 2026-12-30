use gpui::prelude::*;
use gpui::{Context, Entity, SharedString};
use quiver_state::i18n::en::appearance as keys;
use quiver_state::theme::ThemeMode;
use quiver_ui::{ActiveQuiver, PickerEvent, PickerWords, ThemePicker};

use crate::model::{save_theme, AppModel};
use crate::views::settings::SettingsView;

pub(super) fn shown(
    view: &mut SettingsView,
    cx: &mut Context<SettingsView>,
) -> Option<Entity<ThemePicker>> {
    if view.app.read(cx).theme.choice.mode == ThemeMode::Auto {
        return None;
    }
    if view.picker.is_none() {
        view.picker = Some(picker(view, cx));
    }
    view.picker.clone()
}

fn picker(
    view: &SettingsView,
    cx: &mut Context<SettingsView>,
) -> Entity<ThemePicker> {
    let app = view.app.read(cx);
    let (look, words) = (app.theme.choice.manual.look.clone(), words(app));
    let backing = cx.quiver().backing;
    let picker = cx.new(|cx| ThemePicker::new(look, backing, words, cx));
    cx.subscribe(&picker, |view, _, event, cx| {
        view.app.update(cx, |app, cx| hear(app, event.clone(), cx));
    })
    .detach();
    picker
}

fn hear(
    app: &mut AppModel,
    event: PickerEvent,
    cx: &mut Context<AppModel>,
) {
    cx.notify();
    let manual = &mut app.theme.choice.manual;
    match event {
        PickerEvent::Previewed(look) => {
            manual.look = look;
            return;
        }
        PickerEvent::Changed(look) => manual.look = look,
        PickerEvent::Scheme(mode) => manual.scheme = mode.into(),
    }
    save_theme(app.services.key_value.as_ref(), &app.theme.choice);
}

fn words(app: &AppModel) -> PickerWords {
    let t = |key| SharedString::from(app.t(key));
    PickerWords {
        presets: t(keys::PRESETS),
        strength: t(keys::STRENGTH),
        texture: t(keys::TEXTURE),
        follow_system: t(keys::FOLLOW_SYSTEM),
        light: t(keys::LIGHT),
        dark: t(keys::DARK),
        add_color: t(keys::ADD_COLOR),
        remove_color: t(keys::REMOVE_COLOR),
        change_harmony: t(keys::CHANGE_HARMONY),
        previous_presets: t(keys::PREVIOUS_PRESETS),
        more_presets: t(keys::MORE_PRESETS),
    }
}
