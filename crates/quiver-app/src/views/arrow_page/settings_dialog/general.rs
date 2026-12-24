use gpui::prelude::*;
use gpui::{div, App, Div};
use quiver_state::arrow_details::removal::Removal;
use quiver_state::arrow_details::settings_dialog::{InfoLine, Management};
use quiver_state::arrow_details::ArrowActionKind;
use quiver_state::domain::{ArrowDetail, Usage};
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::i18n::{Params, Translator};
use quiver_ui::{IconName, Palette};

use super::row_button::RowButton;
use super::rows::{first_heading, mono_value, next_heading, SettingRow};
use super::{SettingsDialog, SETTINGS};
use crate::views::starting;

pub(super) struct GeneralFacts<'a> {
    pub detail: &'a ArrowDetail,
    pub usage: Option<&'a Usage>,
    pub management: Option<Management>,
    pub has_allowed: bool,
}

fn named(
    detail: &ArrowDetail,
    removal: Removal,
    tr: &Translator,
) -> String {
    let key = match removal {
        Removal::Uninstall => keys::UNINSTALL_NAMED,
        Removal::RemoveFromLibrary => keys::REMOVE_NAMED,
    };
    tr.t_with(key, &Params::new().with("name", detail.name.as_str()))
}

impl SettingsDialog {
    fn remove(
        &self,
        removal: Removal,
        cx: &mut App,
    ) {
        let arrow = self.arrow.read(cx);
        let Some(detail) = arrow.detail() else {
            return;
        };
        let (app, namespace) = (arrow.app().clone(), detail.namespace.clone());
        let kind = match removal {
            Removal::Uninstall => ArrowActionKind::Uninstall,
            Removal::RemoveFromLibrary => ArrowActionKind::RemoveFromLibrary,
        };
        super::close(&app, cx);
        starting::run(&app, &namespace, kind, cx);
    }

    fn ask_again(
        &self,
        cx: &App,
    ) {
        let arrow = self.arrow.read(cx);
        let Some(detail) = arrow.detail() else {
            return;
        };
        let saved = &arrow.app().read(cx).services.saved;
        if let Err(err) = saved.take_back(&self.host, &detail.namespace) {
            log::error!("{}: {err}", detail.namespace);
        }
    }

    fn removal_row(
        &self,
        detail: &ArrowDetail,
        removal: Removal,
        management: &Management,
        tr: &Translator,
        palette: &Palette,
        cx: &mut gpui::Context<Self>,
    ) -> Div {
        let is_possible = management.is_possible(removal);
        let (verb, label, icon) = match removal {
            Removal::Uninstall => ("uninstall", keys::UNINSTALL, IconName::Trash),
            Removal::RemoveFromLibrary => ("remove", keys::REMOVE, IconName::Minus),
        };
        let button = RowButton::Action
            .drawn(format!("{SETTINGS}.{verb}"), tr.t(label), Some(icon))
            .disabled(!is_possible)
            .on_click(cx.listener(move |dialog, _, _, cx| dialog.remove(removal, cx)));
        let row = SettingRow::new(named(detail, removal, tr)).control(button);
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
            .on_click(cx.listener(|dialog, _, _, cx| {
                dialog.ask_again(cx);
                cx.notify();
            }));
        SettingRow::new(tr.t(keys::ALLOWED))
            .control(button)
            .drawn(palette)
    }

    pub(super) fn general(
        &self,
        facts: &GeneralFacts<'_>,
        tr: &Translator,
        palette: &Palette,
        cx: &mut gpui::Context<Self>,
    ) -> Div {
        let info = InfoLine::all_of(facts.detail, facts.usage);
        let has_info = !info.is_empty();
        let info = info.into_iter().map(|line| {
            SettingRow::new(tr.t(line.label))
                .control(mono_value(line.value, palette))
                .drawn(palette)
        });
        let management = facts.management.as_ref();
        let removals: Vec<Div> = management
            .into_iter()
            .flat_map(|management| {
                management
                    .removals
                    .iter()
                    .map(move |one| (*one, management))
            })
            .map(|(one, management)| {
                self.removal_row(facts.detail, one, management, tr, palette, cx)
            })
            .collect();
        let consent = facts.has_allowed.then(|| self.consent_row(tr, palette, cx));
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
