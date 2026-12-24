use gpui::prelude::*;
use gpui::{div, App, Context, Div, SharedString};
use quiver_platform::clock::offset_ms;
use quiver_state::console::build_info::BuildDescriptor;
use quiver_state::i18n::en::{locale_meta, screens, settings as keys};
use quiver_state::i18n::{detect_locale, normalise_preference, translate_in, Key, Params, LOCALES};
use quiver_state::settings::preferences::load_locale;
use quiver_state::settings::{QuiverPart, UpdateStep};
use quiver_ui::inspect::Kind;
use quiver_ui::{Button, IconName, Select, SelectOption};

use super::part_updates::{words_of, PartUpdates, UpdateIds};
use super::rows::{action_button, reported, value_text, SettingRow, SettingSection};
use super::SettingsView;
use crate::model::{desktop_build, AppModel};

const LANGUAGE: &str = "settings.language";
const SYSTEM: &str = "system";
const UPDATES: &str = "settings.about.updates";
const CHECK: &str = "settings.about.check";

pub(super) fn general(
    view: &SettingsView,
    cx: &Context<SettingsView>,
) -> Div {
    let app = view.app.read(cx);
    let language =
        SettingSection::new(app.t(keys::GENERAL_LANGUAGE_TITLE)).child(language_row(view, cx));
    let about = SettingSection::new(app.t(screens::SETTINGS_ABOUT_TITLE))
        .children(QuiverPart::ALL.map(|part| part_row(view, part, cx)))
        .child(updates_row(view, cx));
    div().child(language).child(about)
}

fn language_row(
    view: &SettingsView,
    cx: &Context<SettingsView>,
) -> SettingRow {
    let app = view.app.read(cx);
    let label = app.t(keys::GENERAL_LANGUAGE_LABEL);
    let value = load_locale(app.services.key_value.as_ref()).as_stored();
    let model = view.app.clone();
    let select = Select::new(LANGUAGE)
        .options(languages(app))
        .value(Some(value.to_owned().into()))
        .on_change(move |value, _, cx| {
            let preference = normalise_preference(Some(&value));
            model.update(cx, |app, cx| app.speak(preference, cx));
        });
    let state = format!("value={value}");
    let select = reported(select, LANGUAGE, Kind::Select, label.clone(), state);
    SettingRow::new(LANGUAGE, label)
        .described(app.t(keys::GENERAL_LANGUAGE_HINT))
        .child(select)
}

fn languages(app: &AppModel) -> Vec<SelectOption> {
    let name = |locale| translate_in(locale, locale_meta::NAME, None);
    let detected = Params::new().with("language", name(detect_locale(&[])));
    let system = app
        .translator
        .t_with(keys::GENERAL_LANGUAGE_SYSTEM, &detected);
    let offered = LOCALES
        .iter()
        .map(|locale| SelectOption::new(locale.tag(), name(*locale)));
    std::iter::once(SelectOption::new(SYSTEM, system))
        .chain(offered)
        .collect()
}

fn face_of(part: QuiverPart) -> (&'static str, Key) {
    match part {
        QuiverPart::Desktop => ("settings.about.desktop", screens::SETTINGS_ABOUT_APP),
        QuiverPart::Core => ("settings.about.core", screens::SETTINGS_ABOUT_CORE),
    }
}

fn update_ids_of(part: QuiverPart) -> UpdateIds {
    match part {
        QuiverPart::Desktop => UpdateIds {
            retry: "settings.about.desktop.retry",
            update: "settings.about.desktop.update",
        },
        QuiverPart::Core => UpdateIds {
            retry: "settings.about.core.retry",
            update: "settings.about.core.update",
        },
    }
}

fn build_of(
    part: QuiverPart,
    app: &AppModel,
) -> Option<String> {
    let build = match part {
        QuiverPart::Desktop => Some(desktop_build(&app.services)),
        QuiverPart::Core => app
            .core_versions
            .read(|core| core.as_ref().map(BuildDescriptor::from)),
    };
    build.map(|build| build.words(offset_ms))
}

fn part_row(
    view: &SettingsView,
    part: QuiverPart,
    cx: &App,
) -> SettingRow {
    let app = view.app.read(cx);
    let (id, label) = face_of(part);
    let unknown = || app.t(keys::ENGINE_SELF_UPDATE_UNKNOWN);
    let build = build_of(part, app).unwrap_or_else(unknown);
    let row = SettingRow::new(id, app.t(label)).child(value_text(format!("{id}.value"), build, cx));
    let Some(rows) = view.core.read(cx).card(part).rows() else {
        return row;
    };
    let updates = PartUpdates {
        ids: update_ids_of(part),
        part,
        rows: &rows,
        core: &view.core,
        translator: app.translator,
    };
    let row = row
        .children(updates.retry_button())
        .children(updates.update_button());
    let note = words_of(&rows.note, &app.translator);
    match note.or_else(|| version_ahead(app, rows.available.as_deref())) {
        Some(note) => row.described(note),
        None => row,
    }
}

fn version_ahead(
    app: &AppModel,
    available: Option<&str>,
) -> Option<SharedString> {
    let version = Params::new().with("version", available?);
    let words = app
        .translator
        .t_with(screens::SETTINGS_ABOUT_AHEAD, &version);
    Some(words.into())
}

fn updates_row(
    view: &SettingsView,
    cx: &App,
) -> SettingRow {
    let label = view.app.read(cx).t(keys::ENGINE_SELF_UPDATE_TITLE);
    SettingRow::new(UPDATES, label).child(check_button(view, cx))
}

fn check_button(
    view: &SettingsView,
    cx: &App,
) -> Button {
    let settings = view.core.read(cx);
    let checked = QuiverPart::ALL
        .into_iter()
        .filter(|part| {
            settings
                .card(*part)
                .rows()
                .is_some_and(|rows| rows.can_check)
        })
        .collect::<Vec<_>>();
    let label = view.app.read(cx).t(keys::ENGINE_SELF_UPDATE_CHECK);
    let core = view.core.clone();
    let can_check = !checked.is_empty();
    action_button(
        CHECK,
        IconName::ArrowClockwise,
        label,
        can_check,
        move |_, cx| {
            core.update(cx, |core, cx| {
                for part in &checked {
                    core.take(UpdateStep::Check, *part, cx);
                }
            });
        },
    )
}
