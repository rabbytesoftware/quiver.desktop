use gpui::prelude::*;
use gpui::{div, px, App, Context, Div};
use quiver_state::arrow_details::settings_dialog::SettingsSection;
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::i18n::Translator;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::Button;

use super::{SettingsDialog, SETTINGS};

const GAP: f32 = 8.0;
const PADDING_X: f32 = 28.0;
const PADDING_Y: f32 = 12.0;

fn button(
    verb: &str,
    label: String,
    is_enabled: bool,
) -> Button {
    let id = format!("{SETTINGS}.{verb}");
    Button::new(gpui::SharedString::from(id.clone()))
        .label(label.clone())
        .disabled(!is_enabled)
        .child(probe(id, Kind::Button, label, is_enabled, ""))
}

impl SettingsDialog {
    pub(super) fn is_changed(
        &self,
        shown: SettingsSection,
        cx: &App,
    ) -> bool {
        match shown {
            SettingsSection::Variables => self.variables.read(cx).is_changed(),
            SettingsSection::Version => self.version.read(cx).is_changed(cx),
            _ => false,
        }
    }

    pub(super) fn footer(
        &self,
        shown: SettingsSection,
        tr: &Translator,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if !self.is_changed(shown, cx) {
            return None;
        }
        let (can_apply, label) = match shown {
            SettingsSection::Version => (true, keys::SWITCH),
            _ => (self.variables.read(cx).can_be_saved(), keys::SAVE),
        };
        let cancel = button("cancel", tr.t(keys::CANCEL), true)
            .on_click(cx.listener(move |dialog, _, _, cx| dialog.cancel(shown, cx)));
        let apply = button("apply", tr.t(label), can_apply)
            .on_click(cx.listener(move |dialog, _, _, cx| dialog.apply(shown, cx)));
        let footer = div()
            .flex()
            .flex_none()
            .justify_end()
            .gap(px(GAP))
            .px(px(PADDING_X))
            .py(px(PADDING_Y))
            .child(cancel)
            .child(apply);
        Some(footer)
    }

    fn cancel(
        &self,
        shown: SettingsSection,
        cx: &mut Context<Self>,
    ) {
        match shown {
            SettingsSection::Version => self.version.update(cx, |version, cx| version.cancel(cx)),
            _ => self
                .variables
                .update(cx, |variables, cx| variables.cancel(cx)),
        }
    }

    fn apply(
        &self,
        shown: SettingsSection,
        cx: &mut Context<Self>,
    ) {
        match shown {
            SettingsSection::Version => self.version.update(cx, |version, cx| version.switch(cx)),
            _ => self
                .variables
                .update(cx, |variables, cx| variables.save(cx)),
        }
    }
}
