use gpui::prelude::*;
use gpui::{div, AnyElement, Context, Div};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::arrow_details::page::PageNotice;
use quiver_state::arrow_details::removal::Removal;
use quiver_state::arrow_details::settings_dialog::{ExtensionLine, Management};
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::i18n::Translator;
use quiver_ui::Palette;

use super::row_button::RowButton;
use super::rows::{arrow_row, failed_line, first_heading, mono_value, value};
use super::{SettingsDialog, SETTINGS};
use crate::views::arrow_page::icon::icon_of;
use crate::views::hosted::hosted;
use crate::views::starting::{self, AskedFrom};

fn failure(
    extension: &str,
    notice: &PageNotice,
    palette: &Palette,
) -> Div {
    let id = format!("{SETTINGS}.refused.{extension}");
    failed_line(id, notice.line.clone(), palette)
}

impl SettingsDialog {
    fn start_button(
        &self,
        line: &ExtensionLine,
        action: Action,
        tr: &Translator,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (namespace, name) = (line.entry.namespace.clone(), line.entry.name.clone());
        let id = format!("{SETTINGS}.{}.{namespace}", action.id());
        RowButton::OfAnArrow
            .drawn(id, action.label(tr), None)
            .disabled(line.is_unfit)
            .on_click(cx.listener(move |dialog, _, _, cx| {
                let app = dialog.arrow.read(cx).app().clone();
                let request =
                    StartRequest::new(&dialog.host, &namespace, action.clone()).named(&name);
                starting::start_from(&app, request, AskedFrom::Elsewhere, cx);
            }))
            .into_any_element()
    }

    fn uninstall_button(
        &self,
        line: &ExtensionLine,
        management: Management,
        tr: &Translator,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let namespace = line.entry.namespace.clone();
        let id = format!("{SETTINGS}.uninstall.{namespace}");
        RowButton::OfAnArrow
            .drawn(id, tr.t(keys::UNINSTALL), None)
            .disabled(!management.is_possible())
            .on_click(cx.listener(move |dialog, _, window, cx| {
                let app = dialog.arrow.read(cx).app().clone();
                let asked = starting::remove_from(
                    &app,
                    &namespace,
                    Removal::Uninstall,
                    AskedFrom::Elsewhere,
                    window,
                    cx,
                );
                dialog.asked_removals.extend(asked);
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
            .clone()
            .map(|state| mono_value(state, palette).into_any_element());
        let start = line
            .button
            .clone()
            .map(|action| self.start_button(line, action, tr, cx));
        let used_by = line
            .uninstall
            .filter(|management| !management.is_possible())
            .map(|management| tr.t_count(keys::USED_BY_COUNT, management.used_by))
            .map(|used_by| value(used_by, palette).into_any_element());
        let uninstall = line
            .uninstall
            .map(|management| self.uninstall_button(line, management, tr, cx));
        let controls = [state, used_by, start, uninstall];
        let controls = controls.into_iter().flatten().collect();
        let failed = line
            .notice
            .as_ref()
            .map(|notice| failure(&entry.namespace, notice, palette));
        let row = arrow_row(
            icon_of(&entry.name, &entry.namespace, entry.icon.as_ref()),
            entry.name.clone().into(),
            hosted(&entry.namespace),
            controls,
            palette,
        );
        div().child(row).children(failed)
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
