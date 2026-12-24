use gpui::prelude::*;
use gpui::{div, App, Div, Window};
use quiver_state::arrow_details::removal::Removal;
use quiver_state::arrow_details::settings_dialog::Management;
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::i18n::{Params, Translator};
use quiver_ui::{IconName, Palette};

use super::row_button::RowButton;
use super::rows::{first_heading, mono_value, next_heading, SettingRow};
use super::{SettingsDialog, SETTINGS};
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
        self.asked_removal = asked.or(self.asked_removal.take());
    }

    fn ask_again(
        &self,
        cx: &App,
    ) {
        let arrow = self.arrow.read(cx);
        let Some(detail) = arrow.detail() else {
            return;
        };
        let model = arrow.app().read(cx);
        let saved = model.services.saved.clone();
        let (host, namespace) = (self.host.clone(), detail.namespace.clone());
        model.handle().spawn_blocking(move || {
            if let Err(err) = saved.take_back(&host, &namespace) {
                log::error!("{namespace}: {err}");
            }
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
        let heading = match has_info {
            true => next_heading(tr.t(keys::MANAGE), palette),
            false => first_heading(tr.t(keys::MANAGE), palette),
        };
        let has_management = consent.is_some() || !removals.is_empty();
        div()
            .when(has_info, |body| {
                body.child(first_heading(tr.t(keys::DETAILS), palette))
            })
            .children(info)
            .when(has_management, |body| body.child(heading))
            .children(consent)
            .children(removals)
    }
}
