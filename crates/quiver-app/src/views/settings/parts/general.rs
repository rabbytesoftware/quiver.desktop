use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Context, Entity, IntoElement, SharedString};
use quiver_state::i18n::en::{locale_meta, screens, settings as keys};
use quiver_state::i18n::{
    detect_locale, normalise_preference, translate_in, LocalePreference, Params, Translator,
    LOCALES,
};
use quiver_state::settings::preferences::{load_locale, save_locale};
use quiver_ui::inspect::Kind;
use quiver_ui::{ActiveQuiver, Select, SelectOption};

use super::rows::{probed, row, section};
use crate::model::AppModel;
use crate::views::settings::SettingsView;

const LANGUAGE_WIDTH: f32 = 168.0;

fn set_locale(
    app: &Entity<AppModel>,
    preference: LocalePreference,
    cx: &mut App,
) {
    app.update(cx, |model, cx| {
        save_locale(model.services.key_value.as_ref(), preference);
        let detected = detect_locale(&[]);
        let forced = std::env::var("QUIVER_LOCALE").ok();
        model.translator = Translator::new(preference.resolve(detected, forced.as_deref()));
        cx.notify();
    });
}

pub fn general(
    view: &mut SettingsView,
    cx: &mut Context<SettingsView>,
) -> impl IntoElement {
    let p = cx.quiver().palette;
    let model = view.app.read(cx);
    let title = model.t(keys::GENERAL_LANGUAGE_TITLE);
    let pointer = div()
        .text_size(px(12.0))
        .line_height(px(19.5))
        .text_color(p.muted_foreground)
        .child(model.t(screens::SETTINGS_DEVELOPER_POINTER));
    let language = row(
        &p,
        "settings.language",
        model.t(keys::GENERAL_LANGUAGE_LABEL),
        Some(model.t(keys::GENERAL_LANGUAGE_HINT).into()),
        vec![language_select(&view.app, model)],
    );
    div()
        .flex()
        .flex_col()
        .child(section(&p, title, vec![language]))
        .when(cfg!(debug_assertions), |page| page.child(pointer))
}

fn language_select(
    app: &Entity<AppModel>,
    model: &AppModel,
) -> AnyElement {
    let label = SharedString::from(model.t(keys::GENERAL_LANGUAGE_LABEL));
    let value = load_locale(model.services.key_value.as_ref()).as_stored();
    let app = app.clone();
    let select = Select::new("language")
        .options(languages(model))
        .value(Some(value.to_owned().into()))
        .on_change(move |value, _, cx| {
            set_locale(&app, normalise_preference(Some(&value)), cx);
        });
    probed(
        div().w(px(LANGUAGE_WIDTH)).child(select),
        "settings.language".into(),
        Kind::Select,
        label,
        format!("value={value}"),
    )
}

fn languages(model: &AppModel) -> Vec<SelectOption> {
    let name = |locale| translate_in(locale, locale_meta::NAME, None);
    let detected = Params::new().with("language", name(detect_locale(&[])));
    let system = model
        .translator
        .t_with(keys::GENERAL_LANGUAGE_SYSTEM, &detected);
    let offered = LOCALES
        .iter()
        .map(|locale| SelectOption::new(locale.tag(), name(*locale)));
    std::iter::once(SelectOption::new("system", system))
        .chain(offered)
        .collect()
}
