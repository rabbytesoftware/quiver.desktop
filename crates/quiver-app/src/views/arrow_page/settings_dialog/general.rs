use gpui::prelude::*;
use gpui::{div, App, Context, Div, Window};
use quiver_state::arrow_details::removal::Removal;
use quiver_state::arrow_details::settings_dialog::Management;
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::i18n::{Params, Translator};
use quiver_state::refused::RefusedPress;
use quiver_state::Error;
use quiver_ui::{IconName, Palette};
use tokio::task::JoinError;

use super::row_button::RowButton;
use super::rows::{first_heading, mono_value, next_heading, SettingRow};
use super::{SettingsDialog, SETTINGS};
use crate::bridge::spawn_action;
use crate::model::AppModel;
use crate::views::starting::{self, AskedFrom};

fn named(
    name: &str,
    removal: Removal,
    tr: &Translator,
) -> String {
    let key = match removal {
        Removal::Uninstall => keys::UNINSTALL_NAMED,
        Removal::RemoveFromLibrary => keys::REMOVE_NAMED,
    };
    tr.t_with(key, &Params::new().with("name", name))
}

fn taken_back<T>(
    model: &mut AppModel,
    title: String,
    answer: Result<quiver_state::Result<T>, JoinError>,
    cx: &mut Context<AppModel>,
) {
    let error = match answer {
        Ok(Ok(_)) => return,
        Ok(Err(error)) => error,
        Err(broken) => Error::Backend(broken.to_string()),
    };
    model.refuse(RefusedPress::of(title, &error, &model.translator), cx);
}

impl SettingsDialog {
    fn remove(
        &mut self,
        removal: Removal,
        window: &mut Window,
        cx: &mut App,
    ) {
        let arrow = self.arrow.read(cx);
        let Some(detail) = arrow.detail() else {
            return;
        };
        let (app, namespace) = (arrow.app().clone(), detail.namespace.clone());
        let from = AskedFrom::dialog_of_the_arrow(app.read(cx), SETTINGS);
        let asked = starting::remove_from(&app, &namespace, removal, from, window, cx);
        self.asked_removals.extend(asked);
    }

    fn ask_again(
        &self,
        cx: &mut App,
    ) {
        let arrow = self.arrow.read(cx);
        let Some(detail) = arrow.detail() else {
            return;
        };
        let app = arrow.app().clone();
        let model = app.read(cx);
        let (saved, handle) = (model.services.saved.clone(), model.handle().clone());
        let (host, namespace) = (self.host.clone(), detail.namespace.clone());
        let named = Params::new().with("name", detail.name.as_str());
        let title = model.translator.t_with(keys::ALLOWED_STAYS, &named);
        let taking_back = handle.spawn_blocking(move || saved.take_back(&host, &namespace));
        app.update(cx, |_, cx| {
            spawn_action(cx, &handle, taking_back, |model, answer, cx| {
                taken_back(model, title, answer, cx);
            });
        });
    }

    fn removal_row(
        &self,
        name: &str,
        management: Management,
        tr: &Translator,
        palette: &Palette,
        cx: &mut gpui::Context<Self>,
    ) -> Div {
        let (removal, is_possible) = (management.removal, management.is_possible());
        let (verb, label, icon) = match removal {
            Removal::Uninstall => ("uninstall", keys::UNINSTALL, IconName::Trash),
            Removal::RemoveFromLibrary => ("remove", keys::REMOVE, IconName::Minus),
        };
        let button = RowButton::Action
            .drawn(format!("{SETTINGS}.{verb}"), tr.t(label), Some(icon))
            .disabled(!is_possible)
            .on_click(cx.listener(move |dialog, _, window, cx| {
                dialog.remove(removal, window, cx);
            }));
        let row = SettingRow::new(named(name, removal, tr)).control(button);
        if is_possible {
            return row.drawn(palette);
        }
        row.description(tr.t_count(keys::USED_BY_COUNT, management.used_by))
            .drawn(palette)
    }

    fn consent_row(
        &self,
        tr: &Translator,
        palette: &Palette,
        cx: &mut gpui::Context<Self>,
    ) -> Div {
        let button = RowButton::Action
            .drawn(format!("{SETTINGS}.ask-again"), tr.t(keys::ASK_AGAIN), None)
            .on_click(cx.listener(|dialog, _, _, cx| dialog.ask_again(cx)));
        SettingRow::new(tr.t(keys::ALLOWED))
            .control(button)
            .drawn(palette)
    }

    pub(super) fn general(
        &self,
        name: &str,
        tr: &Translator,
        palette: &Palette,
        cx: &mut gpui::Context<Self>,
    ) -> Div {
        let model = &self.model;
        let has_info = !model.info.is_empty();
        let info = model.info.iter().map(|line| {
            SettingRow::new(tr.t(line.label))
                .control(mono_value(line.value.clone(), palette))
                .drawn(palette)
        });
        let removals: Vec<Div> = model
            .management
            .iter()
            .map(|management| self.removal_row(name, *management, tr, palette, cx))
            .collect();
        let consent = model.has_allowed.then(|| self.consent_row(tr, palette, cx));
        let has_management = consent.is_some() || !removals.is_empty();
        let details = match has_management {
            true => next_heading(tr.t(keys::DETAILS), palette),
            false => first_heading(tr.t(keys::DETAILS), palette),
        };
        div()
            .when(has_management, |body| {
                body.child(first_heading(tr.t(keys::MANAGE), palette))
            })
            .children(consent)
            .children(removals)
            .when(has_info, |body| body.child(details))
            .children(info)
    }
}
