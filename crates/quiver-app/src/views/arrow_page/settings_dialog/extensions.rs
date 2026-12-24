use gpui::prelude::*;
use gpui::{div, AnyElement, Context, Div};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::arrow_details::removal::Removal;
use quiver_state::arrow_details::settings_dialog::ExtensionLine;
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::i18n::Translator;
use quiver_ui::Palette;

use super::row_button::RowButton;
use super::rows::{arrow_row, failed_line, first_heading, mono_value};
use super::{SettingsDialog, SETTINGS};
use crate::views::arrow_page::icon::icon_of;
use crate::views::starting::{self, AskedFrom};

impl SettingsDialog {
    fn start_button(
        &self,
        line: &ExtensionLine,
        action: Action,
        tr: &Translator,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let namespace = line.entry.namespace.clone();
        let id = format!("{SETTINGS}.start.{namespace}");
        RowButton::OfAnArrow
            .drawn(id, action.label(tr), None)
            .on_click(cx.listener(move |dialog, _, _, cx| {
                let app = dialog.arrow.read(cx).app().clone();
                let request = StartRequest::new(&dialog.host, &namespace, action.clone());
                starting::start_from(&app, request, AskedFrom::Modal(SETTINGS), cx);
            }))
            .into_any_element()
    }

    fn uninstall_button(
        &self,
        line: &ExtensionLine,
        tr: &Translator,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let namespace = line.entry.namespace.clone();
        let id = format!("{SETTINGS}.uninstall.{namespace}");
        RowButton::OfAnArrow
            .drawn(id, tr.t(keys::UNINSTALL), None)
            .on_click(cx.listener(move |dialog, _, window, cx| {
                let app = dialog.arrow.read(cx).app().clone();
                starting::remove_from(
                    &app,
                    &namespace,
                    Removal::Uninstall,
                    AskedFrom::Modal(SETTINGS),
                    window,
                    cx,
                );
            }))
            .into_any_element()
    }

    fn extension_row(
        &self,
        line: &ExtensionLine,
        tr: &Translator,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let entry = &line.entry;
        let state = line
            .state
            .map(|state| mono_value(tr.t(state), palette).into_any_element());
        let start = line
            .button
            .clone()
            .map(|action| self.start_button(line, action, tr, cx));
        let uninstall = line
            .can_uninstall
            .then(|| self.uninstall_button(line, tr, cx));
        let controls = state.into_iter().chain(start).chain(uninstall).collect();
        let refusal = line.refusal.clone().map(|message| {
            let id = format!("{SETTINGS}.refused.{}", entry.namespace);
            failed_line(id, message, palette)
        });
        let row = arrow_row(
            icon_of(&entry.name, &entry.namespace, entry.icon.as_ref()),
            entry.name.clone().into(),
            entry.namespace.clone().into(),
            controls,
            palette,
        );
        div().child(row).children(refusal)
    }

    pub(super) fn extensions(
        &self,
        title: String,
        lines: &[ExtensionLine],
        tr: &Translator,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let rows: Vec<Div> = lines
            .iter()
            .map(|line| self.extension_row(line, tr, palette, cx))
            .collect();
        div().child(first_heading(title, palette)).children(rows)
    }
}
