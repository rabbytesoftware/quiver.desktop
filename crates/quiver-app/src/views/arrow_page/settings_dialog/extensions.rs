use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Context, Div};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::arrow_details::page::{NoticeAction, PageNotice};
use quiver_state::arrow_details::removal::Removal;
use quiver_state::arrow_details::settings_dialog::{ExtensionLine, Management};
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::i18n::Translator;
use quiver_ui::Palette;

use super::row_button::RowButton;
use super::rows::{arrow_row, failed_line, first_heading, mono_value, value};
use super::{close, SettingsDialog, SETTINGS};
use crate::model::ArrowDialog;
use crate::views::arrow_page::icon::icon_of;
use crate::views::hosted::hosted;
use crate::views::starting::{self, AskedFrom};

const NEXT_GAP: f32 = 8.0;
const NEXT_BELOW: f32 = 8.0;

impl SettingsDialog {
    fn start_button(
        &self,
        line: &ExtensionLine,
        action: Action,
        tr: &Translator,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let namespace = line.entry.namespace.clone();
        let id = format!("{SETTINGS}.{}.{namespace}", action.id());
        RowButton::OfAnArrow
            .drawn(id, action.label(tr), None)
            .disabled(line.is_unfit)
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
                    AskedFrom::Modal(SETTINGS),
                    window,
                    cx,
                );
                dialog.asked_removals.extend(asked);
            }))
            .into_any_element()
    }

    fn refusal(
        &self,
        extension: &str,
        notice: &PageNotice,
        tr: &Translator,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let id = format!("{SETTINGS}.refused.{extension}");
        let message = failed_line(id, notice.line.clone(), palette);
        let Some(action) = notice.action.clone() else {
            return message;
        };
        let (id, extension) = (
            format!("{SETTINGS}.{}.{extension}", action.id()),
            extension.to_owned(),
        );
        let next = RowButton::NextStep
            .drawn(id, action.label(tr), None)
            .on_click(cx.listener(move |dialog, _, _, cx| {
                dialog.take_next_step(&extension, action.clone(), cx);
            }));
        let next = div().flex_none().pb(px(NEXT_BELOW)).child(next);
        div()
            .flex()
            .items_center()
            .gap(px(NEXT_GAP))
            .child(message.flex_1().min_w_0())
            .child(next)
    }

    fn take_next_step(
        &self,
        extension: &str,
        next: NoticeAction,
        cx: &mut App,
    ) {
        let app = self.arrow.read(cx).app().clone();
        match next {
            NoticeAction::Anyway { action, arrow } => {
                let request = StartRequest::new(&self.host, &arrow, action)
                    .shown_on(extension)
                    .on_any_platform();
                starting::start_from(&app, request, AskedFrom::Modal(SETTINGS), cx);
            }
            NoticeAction::Configure => {
                close(&app, cx);
                app.update(cx, |model, cx| {
                    model.open_arrow(extension, Some(ArrowDialog::Variables), cx);
                });
            }
        }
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
        let refusal = line
            .notice
            .as_ref()
            .map(|notice| self.refusal(&entry.namespace, notice, tr, palette, cx));
        let row = arrow_row(
            icon_of(&entry.name, &entry.namespace, entry.icon.as_ref()),
            entry.name.clone().into(),
            hosted(&entry.namespace),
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
